use anyhow::{Context as _, Result, bail};
use std::{
  collections::BTreeMap,
  fmt::Write,
  path::{Path, PathBuf},
};
use tildr_core::context::Context;
use tildr_git::GitIntegration;
use tildr_repo::ManagedEntry;
use tildr_ui::{color::Colorize, success};
use tildr_utils::pager::page_string;

use crate::{
  profile::{
    COMMON_PROFILE, DEFAULT_PROFILE, Profiles, display_profile_name, normalize_profile_name,
  },
  utils::target::{
    ResolvedTarget, logical_path, resolve_target, scan_all_entries, scan_effective_entries,
  },
};

pub struct DiffArgs {
  pub target: Option<String>,
  pub profiles: Vec<String>,
  pub less: bool,
}

pub fn run(ctx: &Context, args: DiffArgs) -> Result<()> {
  let buf = match args.profiles.as_slice() {
    [] => home_diff(ctx, args.target, None)?,
    [profile] => home_diff(ctx, args.target, Some(profile))?,
    [old, new] => profile_diff(ctx, args.target.as_deref(), old, new)?,
    _ => bail!("Give --profile at most twice."),
  };

  if buf.is_empty() {
    success("No differences");
  } else if args.less {
    page_string(&buf)?;
  } else {
    print!("{buf}");
  }
  Ok(())
}

/// Changes that HOME has over the repository.
fn home_diff(ctx: &Context, target: Option<String>, profile: Option<&str>) -> Result<String> {
  let entries = match (target, profile) {
    (Some(target), _) => match resolve_target(ctx, Some(target), profile)? {
      ResolvedTarget::File(entry) => vec![entry],
      ResolvedTarget::Dir { entries, .. } => entries,
      ResolvedTarget::Interactive => Vec::new(),
    },
    (None, Some(profile)) => entries_of(ctx, profile)?,
    (None, None) => scan_effective_entries(ctx)?,
  };

  let mut buf = String::new();
  for entry in entries {
    let home = ctx.home_path.join(&entry.relative);
    let name = entry.relative.display();
    let source = format!("~/{name} ({})", source_label(&entry.profile));

    if home.is_file() {
      write_diff(
        &mut buf,
        (&entry.repo_path, &source),
        (&home, &format!("~/{name} (HOME)")),
      )?;
    } else if home.is_dir() {
      writeln!(
        buf,
        "{}",
        format!("~/{name} is a directory in HOME").yellow()
      )?;
    } else {
      writeln!(buf, "{}", format!("~/{name} is not in HOME").yellow())?;
    }
  }
  Ok(buf)
}

/// Changes that the variants of `new` have over those of `old`.
fn profile_diff(ctx: &Context, target: Option<&str>, old: &str, new: &str) -> Result<String> {
  let filter = target
    .map(|target| logical_path(ctx, target))
    .transpose()?
    .unwrap_or_default();

  let mut files: BTreeMap<PathBuf, [Option<PathBuf>; 2]> = BTreeMap::new();
  for (index, profile) in [old, new].into_iter().enumerate() {
    for entry in entries_of(ctx, profile)? {
      if entry.relative.starts_with(&filter) {
        files.entry(entry.relative).or_default()[index] = Some(entry.repo_path);
      }
    }
  }
  if let Some(target) = target
    && files.is_empty()
  {
    bail!("Target is in neither profile: {target}");
  }

  let labels = [old, new].map(|profile| source_label(normalize_profile_name(profile)));
  let mut buf = String::new();
  for (relative, variants) in &files {
    let name = relative.display();
    match variants {
      [Some(old), Some(new)] => write_diff(
        &mut buf,
        (old, &format!("~/{name} ({})", labels[0])),
        (new, &format!("~/{name} ({})", labels[1])),
      )?,
      [Some(_), None] => writeln!(buf, "Only in {}: ~/{name}", labels[0])?,
      _ => writeln!(buf, "Only in {}: ~/{name}", labels[1])?,
    }
  }
  Ok(buf)
}

fn entries_of(ctx: &Context, profile: &str) -> Result<Vec<ManagedEntry>> {
  let name = normalize_profile_name(profile);
  let entries: Vec<ManagedEntry> = scan_all_entries(ctx)?
    .into_iter()
    .filter(|entry| entry.profile == name)
    .collect();
  let built_in = name == COMMON_PROFILE || name == DEFAULT_PROFILE;
  if entries.is_empty() && !built_in && !Profiles::load(ctx)?.profiles.contains_key(name) {
    bail!("Profile '{profile}' not found.");
  }
  Ok(entries)
}

fn source_label(profile: &str) -> String {
  match profile {
    COMMON_PROFILE => format!("repository, {}", display_profile_name(profile)),
    name => format!("repository, profile {name}"),
  }
}

fn write_diff(
  buf: &mut String,
  (old, old_label): (&Path, &str),
  (new, new_label): (&Path, &str),
) -> Result<()> {
  // Links would be compared by their target instead of their content.
  let (old, new) = (old.canonicalize()?, new.canonicalize()?);
  if old == new {
    return Ok(());
  }

  let Some(diff) = GitIntegration::diff_files(&old, &new).context("git is needed to compare")?
  else {
    return Ok(());
  };
  writeln!(buf, "{}", format!("--- {old_label}").bold())?;
  writeln!(buf, "{}", format!("+++ {new_label}").bold())?;

  // The header written by git names storage paths, so it is replaced.
  let mut hunks = diff
    .lines()
    .skip_while(|line| !line.starts_with("@@"))
    .peekable();
  if hunks.peek().is_none() {
    writeln!(buf, "The files differ, but not in text that can be shown")?;
  }
  for line in hunks {
    let line = match line.chars().next() {
      Some('+') => line.green(),
      Some('-') => line.red(),
      Some('@') => line.cyan(),
      _ => line.to_string(),
    };
    writeln!(buf, "{line}")?;
  }
  Ok(())
}
