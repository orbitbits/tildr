use std::collections::HashMap;
use std::fmt::Write;
use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context as _, Result};
use console::style;
use dialoguer::Input;
use serde::{Deserialize, Serialize};
use tildr_core::context::Context;
use tildr_fs::{
  paths::{current_dir_under_home, normalize_lexically, resolve_home_path},
  utils::write_atomic,
};
use tildr_repo::scatildr_repo;
use tildr_ui::prompt::MinimalTheme;
use tildr_utils::{
  confirm::confirm,
  fs::{move_file, tildr_dir},
  ops::discard,
  pager::page_string,
};
use walkdir::WalkDir;

use crate::apply::{ApplyArgs, run as apply_profile};
use crate::clean::clean_empty_profile_dirs;
use crate::profile_match::{Machine, MatchRule, matching_profiles};
use crate::utils::{
  auto_commit::auto_commit,
  local_state::{LocalState, ProfileChoice},
};

pub const COMMON_PROFILE: &str = "common";
pub const COMMON_PROFILE_DISPLAY: &str = "no profile";
pub const NO_PROFILE_ALIAS: &str = "no-profile";
pub const DEFAULT_PROFILE: &str = "default";

const MIGRATE_ROOT_EXCLUDES: &[&str] = &[
  ".git",
  ".github",
  ".gitignore",
  ".tildr",
  ".tildrignore",
  COMMON_PROFILE,
  "profiles",
];

pub fn normalize_profile_name(profile: &str) -> &str {
  match profile {
    "no profile" | "no-profile" | "no_profile" => COMMON_PROFILE,
    _ => profile,
  }
}

pub fn display_profile_name(profile: &str) -> &str {
  if profile == COMMON_PROFILE {
    COMMON_PROFILE_DISPLAY
  } else {
    profile
  }
}

pub fn profile_dir(repo_path: &Path, profile: &str) -> PathBuf {
  match normalize_profile_name(profile) {
    COMMON_PROFILE => repo_path.join(COMMON_PROFILE),
    DEFAULT_PROFILE => repo_path.to_path_buf(),
    _ => repo_path.join("profiles").join(profile),
  }
}

pub(crate) fn validate_profile_component(name: &str) -> Result<()> {
  let normalized = normalize_profile_name(name);
  let mut components = Path::new(normalized).components();
  let valid = name == name.trim()
    && !name.is_empty()
    && matches!(components.next(), Some(std::path::Component::Normal(_)))
    && components.next().is_none();

  if !valid {
    anyhow::bail!("Invalid profile name '{name}'. Use a single name without path separators.");
  }

  Ok(())
}

fn validate_named_profile(name: &str) -> Result<()> {
  validate_profile_component(name)?;
  if name == DEFAULT_PROFILE || normalize_profile_name(name) == COMMON_PROFILE {
    anyhow::bail!("'{name}' is a reserved name and cannot be used for a profile.");
  }
  Ok(())
}

fn legacy_common_dir(repo_path: &Path) -> PathBuf {
  repo_path.join("profiles").join(COMMON_PROFILE)
}

fn profile_file_label(profile: &str, file: &str) -> String {
  match profile {
    COMMON_PROFILE => format!("{NO_PROFILE_ALIAS}/{file}"),
    DEFAULT_PROFILE => file.to_string(),
    _ => format!("profiles/{profile}/{file}"),
  }
}

#[derive(Default, Debug)]
pub struct Profiles {
  /// Active profile on this machine.
  pub active: Option<String>,
  pub profiles: HashMap<String, ProfileDef>,
  /// `active` of the versioned file, written by Tildr 0.3.3 or older. It is the
  /// starting point of machines without a choice of their own.
  pub(crate) shared_active: Option<String>,
  pub(crate) source: ActiveSource,
  /// `active` as it was loaded, to notice a choice made since then.
  pub(crate) loaded: Option<String>,
}

/// Where the active profile of this machine comes from.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub(crate) enum ActiveSource {
  /// Nothing chooses a profile.
  #[default]
  Nothing,
  /// `profile set` or `profile unset` on this machine.
  Choice,
  /// A rule of `profile match`.
  Rule(MatchRule),
  /// The versioned file of Tildr 0.3.3 or older.
  Shared,
}

/// Versioned part, stored in `.tildr/profiles.json`.
#[derive(Serialize, Deserialize, Default, Debug)]
struct ProfilesFile {
  #[serde(default, skip_serializing_if = "Option::is_none")]
  active: Option<String>,
  #[serde(default)]
  profiles: HashMap<String, ProfileDef>,
}

#[derive(Serialize, Deserialize, Default, Debug, Clone)]
pub struct ProfileDef {
  pub description: Option<String>,
  /// Machines that use this profile without choosing it.
  #[serde(default, rename = "match", skip_serializing_if = "Vec::is_empty")]
  pub rules: Vec<MatchRule>,
}

impl Profiles {
  fn path(ctx: &Context) -> PathBuf {
    tildr_dir(&ctx.repo_path).join("profiles.json")
  }

  pub fn load(ctx: &Context) -> Result<Self> {
    let path = Self::path(ctx);
    let file: ProfilesFile = if !path.exists() {
      ProfilesFile::default()
    } else {
      let data = fs::read_to_string(&path).context("Failed to read profiles file")?;
      serde_json::from_str(&data).context("Failed to parse profiles file")?
    };

    let (active, source) = match LocalState::load(ctx)?.profile {
      Some(choice) => (choice.active, ActiveSource::Choice),
      None => match matching_profiles(&file.profiles, Machine::current())
        .into_iter()
        .next()
      {
        Some((name, rule)) => (Some(name), ActiveSource::Rule(rule)),
        None if file.active.is_some() => (file.active.clone(), ActiveSource::Shared),
        None => (None, ActiveSource::Nothing),
      },
    };

    Ok(Self {
      loaded: active.clone(),
      active,
      source,
      profiles: file.profiles,
      shared_active: file.active,
    })
  }

  pub fn save(&self, ctx: &Context) -> Result<()> {
    let file = ProfilesFile {
      active: self.shared_active.clone(),
      profiles: self.profiles.clone(),
    };
    let data = serde_json::to_string_pretty(&file).context("Failed to serialize profiles")?;
    write_atomic(&Self::path(ctx), data)?;

    // Saving the definitions must not turn an automatic profile into a choice.
    if self.source != ActiveSource::Choice && self.active == self.loaded {
      return Ok(());
    }
    let mut state = LocalState::load(ctx)?;
    state.profile = Some(ProfileChoice {
      active: self.active.clone(),
    });
    state.save(ctx)
  }

  fn choose(&mut self, active: Option<String>) {
    self.active = active;
    self.source = ActiveSource::Choice;
  }

  /// Follow a profile that was renamed or deleted, without making a choice.
  fn follow(&mut self, from: &str, to: Option<&str>) {
    let to = to.map(str::to_string);
    for active in [&mut self.active, &mut self.loaded, &mut self.shared_active] {
      if active.as_deref() == Some(from) {
        *active = to.clone();
      }
    }
  }

  /// Why the active profile is active, for the user.
  pub(crate) fn reason(&self) -> String {
    match &self.source {
      ActiveSource::Nothing => "nothing chooses one".to_string(),
      ActiveSource::Choice => "chosen on this machine".to_string(),
      ActiveSource::Rule(rule) => format!("matches this machine: {rule}"),
      ActiveSource::Shared => "from a repository of Tildr 0.3.3 or older".to_string(),
    }
  }

  /// Places where a file may be stored for this machine, best first.
  pub(crate) fn candidates(&self, repo_path: &Path, file: &str) -> Vec<(String, PathBuf)> {
    let profiles = repo_path.join("profiles");
    let active = self
      .active
      .as_deref()
      .filter(|active| *active != DEFAULT_PROFILE && *active != COMMON_PROFILE)
      .map(|active| (active, profiles.join(active)));

    active
      .into_iter()
      .chain([
        (COMMON_PROFILE, profile_dir(repo_path, COMMON_PROFILE)),
        (COMMON_PROFILE, legacy_common_dir(repo_path)),
        (DEFAULT_PROFILE, profiles.join(DEFAULT_PROFILE)),
        // Legacy files not yet migrated.
        (DEFAULT_PROFILE, repo_path.to_path_buf()),
      ])
      .map(|(profile, root)| (profile.to_string(), root.join(file)))
      .collect()
  }

  pub fn resolve(&self, repo_path: &Path, file: &str) -> PathBuf {
    self
      .candidates(repo_path, file)
      .into_iter()
      .map(|(_, path)| path)
      .find(|path| path.exists())
      .unwrap_or_else(|| repo_path.join(file))
  }
}

/// Returns the names of all profiles that have a physical copy of `file`,
/// sorted alphabetically.
pub fn variants_of(repo_path: &Path, file: &str, known_profiles: &[String]) -> Vec<String> {
  let mut out: Vec<String> = known_profiles
    .iter()
    .filter(|name| repo_path.join("profiles").join(name).join(file).exists())
    .cloned()
    .collect();
  out.sort();
  out
}

pub fn run(ctx: &Context, mode: &tildr_domain::ProfileMode) -> Result<()> {
  match mode {
    tildr_domain::ProfileMode::Create { name, description } => create(ctx, name, description),
    tildr_domain::ProfileMode::Add { files, from, to } => transfer(ctx, from, to, files, false),
    tildr_domain::ProfileMode::Mv { files, from, to } => transfer(ctx, from, to, files, true),
    tildr_domain::ProfileMode::Delete {
      name,
      dry_run,
      force,
    } => delete(ctx, name, *dry_run, *force),
    tildr_domain::ProfileMode::Rename {
      from,
      to,
      description,
    } => rename(ctx, from.as_deref(), to.as_deref(), description.as_deref()),
    tildr_domain::ProfileMode::List {
      long,
      less,
      json,
      name,
    } => {
      if *json {
        list_json(ctx, name.as_deref())
      } else {
        list(ctx, *long, *less, name.as_deref())
      }
    }
    tildr_domain::ProfileMode::Set { name: Some(name) } => set(ctx, name),
    tildr_domain::ProfileMode::Set { name: None } => follow_rules(ctx),
    tildr_domain::ProfileMode::Match { name: None, .. } => list_rules(ctx),
    tildr_domain::ProfileMode::Match {
      name: Some(name),
      clear: true,
      ..
    } => clear_rules(ctx, name),
    tildr_domain::ProfileMode::Match {
      name: Some(name),
      host,
      os,
      env,
      clear: false,
    } => add_rule(
      ctx,
      name,
      MatchRule::new(host.clone(), os.clone(), env.clone())?,
    ),
    tildr_domain::ProfileMode::Unset => unset(ctx),
    tildr_domain::ProfileMode::Current => current(ctx),
    tildr_domain::ProfileMode::Migrate { dry_run } => migrate(ctx, *dry_run),
  }
}

fn create(ctx: &Context, name: &str, description: &Option<String>) -> Result<()> {
  validate_named_profile(name)?;
  let mut profiles = Profiles::load(ctx)?;
  if profiles.profiles.contains_key(name) {
    anyhow::bail!("Profile '{}' already exists.", name);
  }
  let def = ProfileDef {
    description: description.clone(),
    ..Default::default()
  };
  profiles.profiles.insert(name.to_string(), def);
  fs::create_dir_all(profile_dir(&ctx.repo_path, name))?;
  profiles.save(ctx)?;
  println!(
    "{} Profile '{}' created.",
    style("Created:").green().bold(),
    name
  );
  auto_commit(ctx, &format!("profile create {}", name));
  Ok(())
}

fn repo_entries(ctx: &Context) -> Result<Vec<tildr_repo::ManagedEntry>> {
  scatildr_repo(&ctx.repo_path)
}

fn resolve_files(ctx: &Context, from: &str, files: &[String]) -> Result<Vec<String>> {
  if files.is_empty() {
    let entries = repo_entries(ctx)?;
    if from == DEFAULT_PROFILE {
      // Legacy default means all repo entries are tracked.
      // Return all files so the user can choose or transfer everything.
      let mut names: Vec<String> = entries
        .into_iter()
        .map(|e| e.relative.to_string_lossy().to_string())
        .collect();
      names.sort();
      names.dedup();
      Ok(names)
    } else {
      let mut names: Vec<String> = entries
        .into_iter()
        .filter(|e| e.profile == from)
        .map(|e| e.relative.to_string_lossy().to_string())
        .collect();
      names.sort();
      names.dedup();
      Ok(names)
    }
  } else {
    expand_files(ctx, files, from)
  }
}

fn logical_file_candidates(ctx: &Context, input: &str) -> Vec<PathBuf> {
  let input_path = Path::new(input);
  let mut candidates = Vec::new();

  let parts: Vec<String> = input_path
    .components()
    .filter_map(|component| match component {
      std::path::Component::Normal(part) => Some(part.to_string_lossy().to_string()),
      _ => None,
    })
    .collect();

  match parts.as_slice() {
    [head, rest @ ..] if normalize_profile_name(head) == COMMON_PROFILE && !rest.is_empty() => {
      candidates.push(rest.iter().collect());
    }
    [profiles, _profile, rest @ ..] if profiles == "profiles" && !rest.is_empty() => {
      candidates.push(rest.iter().collect());
    }
    _ => {}
  }

  let home_path = resolve_home_path(input, &ctx.home_path);
  if let Ok(relative) = home_path.strip_prefix(&ctx.home_path) {
    let relative = relative.to_path_buf();
    if !candidates.iter().any(|candidate| candidate == &relative) {
      candidates.push(relative);
    }
  }

  if !input_path.is_absolute()
    && input != "~"
    && !input.starts_with("~/")
    && input != "$HOME"
    && !input.starts_with("$HOME/")
    && let Some(cwd) = current_dir_under_home(&ctx.home_path)
  {
    let cwd_path = normalize_lexically(&cwd.join(input_path));
    if let Ok(relative) = cwd_path.strip_prefix(&ctx.home_path) {
      let relative = relative.to_path_buf();
      if !candidates.iter().any(|candidate| candidate == &relative) {
        candidates.push(relative);
      }
    }
  }

  if candidates.is_empty() {
    candidates.push(PathBuf::from(input));
  }

  candidates
}

fn expand_files(ctx: &Context, files: &[String], from_profile: &str) -> Result<Vec<String>> {
  let base = profile_dir(&ctx.repo_path, from_profile);
  let mut result = Vec::new();
  for file in files {
    let candidates = logical_file_candidates(ctx, file);
    let logical = candidates
      .iter()
      .find(|candidate| base.join(candidate).exists() || ctx.repo_path.join(candidate).exists())
      .unwrap_or(&candidates[0]);
    let profile_path = base.join(logical);
    let path = if profile_path.exists() {
      profile_path
    } else {
      ctx.repo_path.join(logical)
    };

    if path.is_dir() {
      let strip_base = if path.starts_with(&base) {
        &base
      } else {
        &ctx.repo_path
      };
      for entry in WalkDir::new(&path).into_iter().filter_map(|e| e.ok()) {
        if entry.file_type().is_file() {
          let relative = entry
            .path()
            .strip_prefix(strip_base)
            .unwrap_or(entry.path())
            .to_string_lossy()
            .to_string();
          result.push(relative);
        }
      }
    } else if path.exists() {
      let relative = path
        .strip_prefix(&base)
        .unwrap_or(&path)
        .to_string_lossy()
        .to_string();
      result.push(relative);
    } else {
      result.push(logical.to_string_lossy().to_string());
    }
  }
  result.sort();
  result.dedup();
  Ok(result)
}

fn transfer(
  ctx: &Context,
  from: &str,
  to: &str,
  files: &[String],
  remove_source: bool,
) -> Result<()> {
  let from = normalize_profile_name(from);
  let to = normalize_profile_name(to);
  validate_profile_component(from)?;
  validate_profile_component(to)?;

  if from == to {
    println!("{}", style("Source and destination are the same.").dim());
    return Ok(());
  }

  let profiles = Profiles::load(ctx)?;

  if from != DEFAULT_PROFILE && from != COMMON_PROFILE && !profiles.profiles.contains_key(from) {
    anyhow::bail!("Profile '{}' not found.", from);
  }

  if to != DEFAULT_PROFILE && to != COMMON_PROFILE && !profiles.profiles.contains_key(to) {
    anyhow::bail!("Profile '{}' not found.", to);
  }

  let file_list = resolve_files(ctx, from, files)?;
  if file_list.is_empty() {
    println!("{}", style("Nothing to do.").dim());
    return Ok(());
  }

  let action = if remove_source { "Moved" } else { "Added" };
  let action_fn = |s: &str| -> String {
    if remove_source {
      style(s).cyan().to_string()
    } else {
      style(s).green().to_string()
    }
  };

  let from_profile = from != DEFAULT_PROFILE;
  let to_profile = to != DEFAULT_PROFILE;
  let mut count = 0;

  for file in &file_list {
    let src = profile_dir(&ctx.repo_path, from).join(file);

    if src.symlink_metadata().is_err() {
      println!("  {} {} (file not found)", style("Skipped:").yellow(), file);
      continue;
    }

    let dst = if to_profile {
      let dir = profile_dir(&ctx.repo_path, to);
      if let Some(parent) = dir.join(file).parent() {
        fs::create_dir_all(parent)?;
      }
      dir.join(file)
    } else {
      ctx.repo_path.join(file)
    };

    if dst.symlink_metadata().is_ok() {
      println!(
        "  {} {} (destination already exists)",
        style("Skipped:").yellow(),
        file
      );
      continue;
    }

    if remove_source {
      move_file(&src, &dst)?;
    } else {
      fs::copy(&src, &dst)?;
    }

    count += 1;
    let direction = format!(
      "{} -> {}",
      profile_file_label(from, file),
      profile_file_label(to, file)
    );
    println!("  {} {}", action_fn(action), direction);
  }

  if count == 0 {
    println!("{}", style("Nothing to do.").dim());
    return Ok(());
  }

  if remove_source {
    clean_empty_profile_dirs(ctx, false)?;
  }

  if remove_source && from_profile && from != COMMON_PROFILE {
    // Clean up empty profile directory
    let dir = ctx.repo_path.join("profiles").join(from);
    if dir.exists() && dir.read_dir()?.next().is_none() {
      fs::remove_dir(&dir)?;
    }
  }

  relink_effective_profile(ctx)?;

  auto_commit(
    ctx,
    &format!(
      "profile {} {} -> {} ({count})",
      if remove_source { "mv" } else { "add" },
      from,
      to
    ),
  );
  Ok(())
}

fn delete(ctx: &Context, name: &str, dry_run: bool, force: bool) -> Result<()> {
  validate_named_profile(name)?;
  let mut profiles = Profiles::load(ctx)?;
  profiles
    .profiles
    .remove(name)
    .with_context(|| format!("Profile '{name}' not found."))?;

  let profile_path = profile_dir(&ctx.repo_path, name);
  let common_dir = profile_dir(&ctx.repo_path, COMMON_PROFILE);
  let contents = ProfileContents::compare(&profile_path, &common_dir)?;

  if !contents.differing.is_empty() {
    println!(
      "{}",
      style("These variants differ from the no-profile files and will go to the trash:").yellow()
    );
    for relative in &contents.differing {
      println!("  {}", relative.display());
    }
  }

  if dry_run {
    for relative in &contents.orphans {
      println!(
        "  {} {}",
        style("Would restore:").cyan(),
        relative.display()
      );
    }
    println!("{} Profile '{name}'.", style("Would delete:").cyan());
    return Ok(());
  }

  if !contents.differing.is_empty() {
    confirm(force, &format!("Delete profile '{name}'? [y/N]: "))?;
  }

  // Files that exist only in this profile stay available in common/.
  for relative in &contents.orphans {
    let target = common_dir.join(relative);
    if let Some(parent) = target.parent() {
      fs::create_dir_all(parent)?;
    }
    fs::copy(profile_path.join(relative), &target)?;
    println!("  {} {}", style("Restored:").green(), relative.display());
  }

  if contents.differing.is_empty() {
    if profile_path.exists() {
      fs::remove_dir_all(&profile_path)?;
    }
  } else {
    discard(&profile_path)?;
  }

  profiles.follow(name, None);
  profiles.save(ctx)?;
  println!(
    "{} Profile '{name}' deleted.",
    style("Deleted:").red().bold()
  );
  relink_effective_profile(ctx)?;
  auto_commit(ctx, &format!("profile delete {name}"));
  Ok(())
}

/// Files of a profile, compared with the shared ones.
#[derive(Default)]
struct ProfileContents {
  /// Not in common/, so deleting the profile moves them there.
  orphans: Vec<PathBuf>,
  /// In common/ with other content, or impossible to compare.
  differing: Vec<PathBuf>,
}

impl ProfileContents {
  fn compare(profile_path: &Path, common_dir: &Path) -> Result<Self> {
    let mut contents = Self::default();
    if !profile_path.exists() {
      return Ok(contents);
    }

    for entry in WalkDir::new(profile_path).sort_by_file_name() {
      let entry = entry?;
      if entry.file_type().is_dir() {
        continue;
      }

      let relative = entry.path().strip_prefix(profile_path)?.to_path_buf();
      let shared = common_dir.join(&relative);
      if entry.file_type().is_file() && shared.symlink_metadata().is_err() {
        contents.orphans.push(relative);
      } else if !entry.file_type().is_file()
        || !shared.is_file()
        || fs::read(entry.path())? != fs::read(&shared)?
      {
        contents.differing.push(relative);
      }
    }
    Ok(contents)
  }
}

fn rename(
  ctx: &Context,
  from: Option<&str>,
  to: Option<&str>,
  description: Option<&str>,
) -> Result<()> {
  let should_prompt_description = from.is_none() || to.is_none();
  let from = prompt_required("Enter current profile name", from)?;
  let to = prompt_required("Enter new profile name", to)?;

  validate_named_profile(&from)?;
  validate_named_profile(&to)?;

  if from == to {
    println!("{}", style("Source and destination are the same.").dim());
    return Ok(());
  }

  let mut profiles = Profiles::load(ctx)?;

  if !profiles.profiles.contains_key(&from) {
    anyhow::bail!("Profile '{from}' not found.");
  }

  if profiles.profiles.contains_key(&to) {
    anyhow::bail!("Profile '{to}' already exists.");
  }

  let old_dir = ctx.repo_path.join("profiles").join(&from);
  let new_dir = ctx.repo_path.join("profiles").join(&to);
  if new_dir.symlink_metadata().is_ok() {
    anyhow::bail!("Profile directory '{}' already exists.", new_dir.display());
  }

  if old_dir.exists() {
    fs::rename(&old_dir, &new_dir)?;
  } else {
    fs::create_dir_all(&new_dir)?;
  }

  // Move the profile definition
  let mut def = profiles
    .profiles
    .remove(&from)
    .context("Profile not found")?;
  def.description =
    resolve_rename_description(&def.description, description, should_prompt_description)?;
  profiles.profiles.insert(to.clone(), def);

  // If the renamed profile was active, update the active profile
  let was_active = profiles.active.as_deref() == Some(&from);
  profiles.follow(&from, Some(&to));

  profiles.save(ctx)?;

  println!(
    "{} Profile '{from}' renamed to '{to}'.",
    style("Renamed:").green().bold()
  );
  if was_active {
    relink_effective_profile(ctx)?;
  }
  auto_commit(ctx, &format!("profile rename {from} {to}"));
  Ok(())
}

fn prompt_required(prompt: &str, value: Option<&str>) -> Result<String> {
  if let Some(value) = value.filter(|value| !value.trim().is_empty()) {
    return Ok(value.trim().to_string());
  }

  loop {
    let input: String = Input::with_theme(&MinimalTheme)
      .with_prompt(prompt)
      .interact_text()?;
    let input = input.trim();
    if !input.is_empty() {
      return Ok(input.to_string());
    }
    println!("{}", style("Value cannot be empty.").yellow());
  }
}

fn resolve_rename_description(
  current: &Option<String>,
  description: Option<&str>,
  should_prompt: bool,
) -> Result<Option<String>> {
  if let Some(description) = description {
    let description = description.trim();
    return Ok((!description.is_empty()).then(|| description.to_string()));
  }

  if !should_prompt {
    return Ok(current.clone());
  }

  let prompt = match current.as_deref() {
    Some(current) if !current.is_empty() => format!("Enter description [{current}]"),
    _ => "Enter description".to_string(),
  };
  let input: String = Input::with_theme(&MinimalTheme)
    .with_prompt(prompt)
    .allow_empty(true)
    .interact_text()?;
  let input = input.trim();

  if input.is_empty() {
    Ok(current.clone())
  } else {
    Ok(Some(input.to_string()))
  }
}

fn list(ctx: &Context, long: bool, less: bool, name: Option<&str>) -> Result<()> {
  let profiles = Profiles::load(ctx)?;
  let known_profiles: Vec<String> = profiles.profiles.keys().cloned().collect();

  let names: Vec<String> = if let Some(name) = name {
    validate_named_profile(name)?;
    let name = normalize_profile_name(name);
    if !profiles.profiles.contains_key(name) {
      anyhow::bail!("Profile '{name}' not found.");
    }
    vec![name.to_string()]
  } else {
    if profiles.profiles.is_empty() {
      println!("{}", style("No profiles defined.").dim());
      return Ok(());
    }
    let mut names: Vec<String> = profiles.profiles.keys().cloned().collect();
    names.sort();
    names
  };

  let mut buf = String::new();

  for name in &names {
    let def = &profiles.profiles[name.as_str()];
    let marker = if profiles.active.as_deref() == Some(name.as_str()) {
      style(" (active)").green().bold().to_string()
    } else {
      String::new()
    };
    let desc = def.description.as_deref().unwrap_or("no description");

    // Scan profile directory on disk to get file count
    let profile_dir = ctx.repo_path.join("profiles").join(name);
    let file_count = if profile_dir.exists() {
      WalkDir::new(&profile_dir)
        .into_iter()
        .filter_map(|e| e.ok())
        .filter(|e| e.file_type().is_file())
        .count()
    } else {
      0
    };

    if long {
      writeln!(buf, "  {marker}{} — {desc}", style(name).cyan())?;
      if file_count == 0 {
        writeln!(buf, "    (no files)")?;
      } else {
        for entry in WalkDir::new(&profile_dir)
          .into_iter()
          .filter_map(|e| e.ok())
          .filter(|e| e.file_type().is_file())
        {
          let relative = entry
            .path()
            .strip_prefix(&profile_dir)
            .unwrap_or(entry.path());
          writeln!(buf, "    {}", relative.display())?;
        }
      }
    } else {
      writeln!(
        buf,
        "  {marker}{} — {desc} [{file_count} file(s)]",
        style(name).cyan()
      )?;
    }

    // Show variants in long mode
    if long && file_count > 0 {
      for entry in WalkDir::new(&profile_dir)
        .into_iter()
        .filter_map(|e| e.ok())
        .filter(|e| e.file_type().is_file())
      {
        let relative = entry
          .path()
          .strip_prefix(&profile_dir)
          .unwrap_or(entry.path());
        let file_str = relative.to_string_lossy();
        let variants = variants_of(&ctx.repo_path, &file_str, &known_profiles);
        if variants.len() > 1 {
          writeln!(
            buf,
            "    {} variants: {}",
            style(&*file_str).dim(),
            variants.join(", ")
          )?;
        }
      }
    }
  }

  if less {
    page_string(&buf)?;
  } else {
    print!("{buf}");
  }

  Ok(())
}

fn set(ctx: &Context, name: &str) -> Result<()> {
  validate_named_profile(name)?;
  let mut profiles = Profiles::load(ctx)?;
  if !profiles.profiles.contains_key(name) {
    anyhow::bail!("Profile '{name}' not found.");
  }
  profiles.choose(Some(name.to_string()));
  profiles.save(ctx)?;
  println!(
    "{} Profile '{name}' activated.",
    style("Set:").green().bold()
  );
  relink_effective_profile(ctx)?;
  auto_commit(ctx, &format!("profile set {name}"));
  Ok(())
}

fn unset(ctx: &Context) -> Result<()> {
  let mut profiles = Profiles::load(ctx)?;
  if profiles.active.is_none() {
    println!("{}", style("No profile is currently active.").dim());
    return Ok(());
  }
  let old = profiles.active.clone();
  profiles.choose(None);
  profiles.save(ctx)?;
  println!(
    "{} Profile '{}' deactivated.",
    style("Unset:").yellow().bold(),
    old.unwrap_or_default()
  );
  relink_effective_profile(ctx)?;
  auto_commit(ctx, "profile unset");
  Ok(())
}

/// Forget the choice of this machine, so the rules decide again.
fn follow_rules(ctx: &Context) -> Result<()> {
  let mut state = LocalState::load(ctx)?;
  if state.profile.take().is_some() {
    state.save(ctx)?;
  }
  let profiles = Profiles::load(ctx)?;
  println!(
    "{} {} ({})",
    style("Automatic:").green().bold(),
    profiles.active.as_deref().unwrap_or("no profile"),
    profiles.reason()
  );
  relink_effective_profile(ctx)
}

fn add_rule(ctx: &Context, name: &str, rule: MatchRule) -> Result<()> {
  update_rules(ctx, name, "match", |rules| {
    if rules.contains(&rule) {
      anyhow::bail!("Profile '{name}' already has this rule.");
    }
    println!(
      "{} '{name}' is used when {rule}",
      style("Rule added:").green().bold()
    );
    rules.push(rule);
    Ok(())
  })
}

fn clear_rules(ctx: &Context, name: &str) -> Result<()> {
  update_rules(ctx, name, "match --clear", |rules| {
    println!(
      "{} {} rule(s) of '{name}'",
      style("Removed:").yellow().bold(),
      rules.len()
    );
    rules.clear();
    Ok(())
  })
}

fn update_rules(
  ctx: &Context,
  name: &str,
  operation: &str,
  update: impl FnOnce(&mut Vec<MatchRule>) -> Result<()>,
) -> Result<()> {
  let mut profiles = Profiles::load(ctx)?;
  let before = profiles.active.clone();
  let def = profiles
    .profiles
    .get_mut(name)
    .with_context(|| format!("Profile '{name}' not found."))?;
  update(&mut def.rules)?;
  profiles.save(ctx)?;

  let current = Profiles::load(ctx)?;
  if current.active != before {
    println!(
      "Active profile: {} ({})",
      current.active.as_deref().unwrap_or("none"),
      current.reason()
    );
    relink_effective_profile(ctx)?;
  }
  auto_commit(ctx, &format!("profile {operation} {name}"));
  Ok(())
}

fn list_rules(ctx: &Context) -> Result<()> {
  let profiles = Profiles::load(ctx)?;
  let machine = Machine::current();
  println!(
    "This machine: host {}, os {}",
    machine.host,
    machine.systems.join(" or ")
  );

  let mut names: Vec<_> = profiles
    .profiles
    .iter()
    .filter(|(_, def)| !def.rules.is_empty())
    .collect();
  names.sort_by_key(|(name, _)| name.as_str());
  if names.is_empty() {
    println!(
      "{}",
      style("No rules. Add one with: tildr profile match <name> --host <pattern>").dim()
    );
  }
  for (name, def) in names {
    for rule in &def.rules {
      let result = if rule.matches(machine) {
        style("matches").green()
      } else {
        style("does not match").dim()
      };
      println!("  {}  {rule}  {result}", style(name).cyan());
    }
  }

  let matching = matching_profiles(&profiles.profiles, machine);
  if matching.len() > 1 {
    println!(
      "More than one profile matches; '{}' is used (more conditions first, then by name).",
      matching[0].0
    );
  }
  println!(
    "Active profile: {} ({})",
    profiles.active.as_deref().unwrap_or("none"),
    profiles.reason()
  );
  Ok(())
}

#[derive(Serialize)]
struct ProfileSummary<'a> {
  name: &'a str,
  description: Option<&'a str>,
  active: bool,
  files: Vec<String>,
  #[serde(rename = "match")]
  rules: &'a [MatchRule],
}

fn list_json(ctx: &Context, name: Option<&str>) -> Result<()> {
  let profiles = Profiles::load(ctx)?;
  if let Some(name) = name
    && !profiles.profiles.contains_key(name)
  {
    anyhow::bail!("Profile '{name}' not found.");
  }

  let entries = repo_entries(ctx)?;
  let mut summaries: Vec<ProfileSummary<'_>> = profiles
    .profiles
    .iter()
    .filter(|(profile, _)| name.is_none_or(|name| name == profile.as_str()))
    .map(|(profile, def)| ProfileSummary {
      name: profile,
      description: def.description.as_deref(),
      active: profiles.active.as_ref() == Some(profile),
      files: entries
        .iter()
        .filter(|entry| entry.profile == *profile)
        .map(|entry| format!("~/{}", entry.relative.display()))
        .collect(),
      rules: &def.rules,
    })
    .collect();
  summaries.sort_by_key(|summary| summary.name);
  println!("{}", serde_json::to_string_pretty(&summaries)?);
  Ok(())
}

fn relink_effective_profile(ctx: &Context) -> Result<()> {
  apply_profile(
    ctx,
    ApplyArgs {
      quiet: false,
      ..Default::default()
    },
  )
}

fn current(ctx: &Context) -> Result<()> {
  let profiles = Profiles::load(ctx)?;
  match &profiles.active {
    Some(name) => println!(
      "Active profile: {} ({})",
      style(name).cyan(),
      profiles.reason()
    ),
    None => println!("No profile is currently active. Using no-profile files."),
  }
  Ok(())
}

fn migrate(ctx: &Context, dry_run: bool) -> Result<()> {
  // Find files at repo root that should be in common/
  let root_entries: Vec<_> = fs::read_dir(&ctx.repo_path)?
    .filter_map(|e| e.ok())
    .filter(|e| {
      let name = e.file_name().to_string_lossy().to_string();
      !MIGRATE_ROOT_EXCLUDES.contains(&name.as_str())
    })
    .collect();

  let common_dir = profile_dir(&ctx.repo_path, COMMON_PROFILE);

  let mut count = 0;

  for entry in &root_entries {
    let name = entry.file_name().to_string_lossy().to_string();

    // Skip if already exists in common/
    let target = common_dir.join(&name);
    if target.exists() {
      println!(
        "  {} {} (already in common/)",
        style("Skipped:").dim(),
        name
      );
      continue;
    }

    if dry_run {
      println!(
        "  {} {} -> common/{name}",
        style("Would migrate:").cyan(),
        name
      );
    } else {
      let source = entry.path();
      if let Some(parent) = target.parent() {
        fs::create_dir_all(parent)?;
      }
      fs::rename(&source, &target)?;
      println!("  {} {} -> common/{name}", style("Migrated:").green(), name);
    }
    count += 1;
  }

  let legacy_common_dir = legacy_common_dir(&ctx.repo_path);
  if legacy_common_dir.exists() {
    for entry in WalkDir::new(&legacy_common_dir)
      .into_iter()
      .filter_map(|e| e.ok())
      .filter(|e| e.file_type().is_file())
    {
      let relative = entry
        .path()
        .strip_prefix(&legacy_common_dir)
        .unwrap_or(entry.path());
      let target = common_dir.join(relative);

      if target.exists() {
        println!(
          "  {} profiles/common/{} (already in common/)",
          style("Skipped:").dim(),
          relative.display()
        );
        continue;
      }

      if dry_run {
        println!(
          "  {} profiles/common/{} -> common/{}",
          style("Would migrate:").cyan(),
          relative.display(),
          relative.display()
        );
      } else {
        if let Some(parent) = target.parent() {
          fs::create_dir_all(parent)?;
        }
        fs::rename(entry.path(), &target)?;
        println!(
          "  {} profiles/common/{} -> common/{}",
          style("Migrated:").green(),
          relative.display(),
          relative.display()
        );
      }

      count += 1;
    }

    let has_remaining_files = WalkDir::new(&legacy_common_dir)
      .into_iter()
      .filter_map(|e| e.ok())
      .any(|e| e.file_type().is_file());
    if !dry_run && !has_remaining_files {
      fs::remove_dir_all(&legacy_common_dir)?;
    }
  }

  if count == 0 {
    println!("{}", style("Nothing to migrate.").dim());
    return Ok(());
  }

  if !dry_run {
    auto_commit(ctx, &format!("migrate {count} file(s) to common/"));
  }

  if dry_run {
    println!(
      "\n{} {count} file(s) would be moved to common/ (dry run)",
      style("Would migrate:").cyan()
    );
  } else {
    println!(
      "\n{} {count} file(s) migrated to common/",
      style("Migrated:").green().bold()
    );
  }

  Ok(())
}
