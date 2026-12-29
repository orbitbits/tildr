use anyhow::{Context as AnyhowContext, Result};
use serde::{Deserialize, Serialize};
use std::{
  collections::{BTreeMap, BTreeSet, HashMap},
  fmt::Write,
  fs,
  path::{Path, PathBuf},
};
use tildr_core::context::Context;
use tildr_fs::{
  paths::{expand_home, normalize_lexically},
  symlink::{create_symlink, is_symlink, is_symlink_to},
};
use tildr_ui::info;
use tildr_utils::{fs::format_size, pager::page_string};

use crate::{
  profile::{Profiles, display_profile_name, normalize_profile_name},
  utils::target::{
    ManagedEntryProfile, effective_entries, scan_all_entries_with_profile, storage_to_home_relative,
  },
};

#[derive(Debug, Serialize, Deserialize)]
struct ExportFile {
  version: u32,
  files: Vec<String>,
}

#[derive(Default)]
pub struct ListArgs {
  pub tree: bool,
  pub long: bool,
  pub source: bool,
  pub export: Option<String>,
  pub import: Option<String>,
  pub less: bool,
  pub json: bool,
  pub profile: Option<String>,
}

pub fn run(ctx: &Context, args: ListArgs) -> Result<()> {
  if !ctx.repo_path.exists() {
    if args.json {
      anyhow::bail!("Repository not initialized. Run `tildr init` first.");
    }
    info("Repository not initialized. Run `tildr init` first.");
    return Ok(());
  }

  if let Some(ref path) = args.export {
    return export_to_file(ctx, path, args.profile.as_deref());
  }

  if let Some(ref path) = args.import {
    return import_from_file(ctx, path);
  }

  let entries = scan_all_entries_with_profile(ctx)?;

  if entries.is_empty() && !args.json {
    info("No managed files. Run `tildr add <file>` to start.");
    return Ok(());
  }

  // Group entries by logical filepath to detect variants
  let mut by_filepath: HashMap<PathBuf, Vec<ManagedEntryProfile>> = HashMap::new();
  for entry in entries {
    by_filepath
      .entry(entry.filepath.clone())
      .or_default()
      .push(entry);
  }

  let profiles = Profiles::load(ctx)?;

  // If --profile is specified, filter to only that profile's files.
  // Otherwise show the effective variant for each logical filepath:
  // active profile -> common -> default -> legacy root.
  let mut entries_to_show: Vec<ManagedEntryProfile> = if let Some(ref profile_name) = args.profile {
    let profile_name = normalize_profile_name(profile_name);
    by_filepath
      .values()
      .flat_map(|v| v.iter().filter(|e| e.profile == profile_name).cloned())
      .collect()
  } else {
    effective_entries(&ctx.repo_path, &profiles, &by_filepath)
  };
  entries_to_show.sort_by(|left, right| left.filepath.cmp(&right.filepath));

  if args.json {
    return print_json(ctx, &entries_to_show, &by_filepath);
  }

  if entries_to_show.is_empty() {
    if args.profile.is_some() {
      info("No managed files for the specified profile.");
    } else {
      info("No managed files for the active profile. Use --profile to inspect another profile.");
    }
    return Ok(());
  }

  let count = entries_to_show.len();
  let mut buf = String::new();

  if args.source {
    write_source(ctx, &entries_to_show, &mut buf)?;
  } else if args.tree {
    write_tree(&entries_to_show, &mut buf)?;
  } else if args.long {
    write_long(&entries_to_show, &mut buf, &by_filepath)?;
  } else {
    write_compact(&entries_to_show, &mut buf)?;
  }

  writeln!(buf, "\n{} file(s) managed", count)?;

  if args.less {
    page_string(&buf)?;
  } else {
    print!("{}", buf);
  }

  Ok(())
}

#[derive(Serialize)]
struct ListedFile {
  filepath: String,
  profile: String,
  source: String,
  size: u64,
  /// Other profiles with a variant of the file.
  variants: Vec<String>,
}

fn print_json(
  ctx: &Context,
  entries: &[ManagedEntryProfile],
  by_filepath: &HashMap<PathBuf, Vec<ManagedEntryProfile>>,
) -> Result<()> {
  let mut files = Vec::with_capacity(entries.len());
  for entry in entries {
    let variants: BTreeSet<String> = by_filepath
      .get(&entry.filepath)
      .into_iter()
      .flatten()
      .filter(|variant| variant.profile != entry.profile)
      .map(|variant| variant.profile.clone())
      .collect();
    files.push(ListedFile {
      filepath: home_display(&entry.filepath),
      profile: entry.profile.clone(),
      source: repo_display(ctx, &entry.repo_path),
      size: fs::metadata(&entry.repo_path)?.len(),
      variants: variants.into_iter().collect(),
    });
  }
  println!("{}", serde_json::to_string_pretty(&files)?);
  Ok(())
}

fn write_source(ctx: &Context, entries: &[ManagedEntryProfile], buf: &mut String) -> Result<()> {
  let profile_width = entries
    .iter()
    .map(|e| display_profile_name(&e.profile).len())
    .max()
    .unwrap_or(7)
    .max(7);

  let path_width = entries
    .iter()
    .map(|e| repo_display(ctx, &e.repo_path).len())
    .max()
    .unwrap_or(4)
    .max(4);

  writeln!(
    buf,
    "{:<width_p$}  {:<width_f$}",
    "PROFILE",
    "PATH",
    width_p = profile_width,
    width_f = path_width
  )?;

  for entry in entries {
    writeln!(
      buf,
      "{:<width_p$}  {:<width_f$}",
      display_profile_name(&entry.profile),
      repo_display(ctx, &entry.repo_path),
      width_p = profile_width,
      width_f = path_width
    )?;
  }

  Ok(())
}

fn repo_display(ctx: &Context, path: &Path) -> String {
  path
    .strip_prefix(&ctx.home_path)
    .map(|relative| format!("~/{}", relative.display()))
    .unwrap_or_else(|_| path.display().to_string())
}

fn write_compact(entries: &[ManagedEntryProfile], buf: &mut String) -> Result<()> {
  let profile_width = entries
    .iter()
    .map(|e| display_profile_name(&e.profile).len())
    .max()
    .unwrap_or(7)
    .max(7);

  let filepath_width = entries
    .iter()
    .map(|e| home_display(&e.filepath).len())
    .max()
    .unwrap_or(8)
    .max(8);

  writeln!(
    buf,
    "{:<width_p$}  {:<width_f$}",
    "PROFILE",
    "FILEPATH",
    width_p = profile_width,
    width_f = filepath_width
  )?;

  for entry in entries {
    writeln!(
      buf,
      "{:<width_p$}  {:<width_f$}",
      display_profile_name(&entry.profile),
      home_display(&entry.filepath),
      width_p = profile_width,
      width_f = filepath_width
    )?;
  }

  Ok(())
}

fn write_long(
  entries: &[ManagedEntryProfile],
  buf: &mut String,
  by_filepath: &HashMap<PathBuf, Vec<ManagedEntryProfile>>,
) -> Result<()> {
  let profile_width = entries
    .iter()
    .map(|e| display_profile_name(&e.profile).len())
    .max()
    .unwrap_or(7)
    .max(7);

  let filepath_width = entries
    .iter()
    .map(|e| home_display(&e.filepath).len())
    .max()
    .unwrap_or(8)
    .max(8);

  writeln!(
    buf,
    "{:<width_p$}  {:<width_f$}  TYPE  SIZE",
    "PROFILE",
    "FILEPATH",
    width_p = profile_width,
    width_f = filepath_width
  )?;

  for entry in entries {
    let metadata = fs::metadata(&entry.repo_path)?;

    let file_type = if metadata.is_dir() { "dir" } else { "file" };
    let size = if metadata.is_file() {
      format_size(metadata.len())
    } else {
      format_size(0)
    };

    writeln!(
      buf,
      "{:<width_p$}  {:<width_f$}  {:<4}  {}",
      display_profile_name(&entry.profile),
      home_display(&entry.filepath),
      file_type,
      size,
      width_p = profile_width,
      width_f = filepath_width
    )?;

    // Show variants if this file exists in multiple profiles
    if let Some(variants) = by_filepath.get(&entry.filepath)
      && variants.len() > 1
    {
      let mut variant_profiles: Vec<String> = variants
        .iter()
        .filter(|v| v.profile != entry.profile)
        .map(|v| display_profile_name(&v.profile).to_string())
        .collect();
      variant_profiles.sort();
      variant_profiles.dedup();
      if !variant_profiles.is_empty() {
        writeln!(
          buf,
          "    {} variants: {}",
          home_display(&entry.filepath),
          variant_profiles.join(", ")
        )?;
      }
    }
  }

  Ok(())
}

fn home_display(path: &Path) -> String {
  if path.as_os_str().is_empty() {
    "~".to_string()
  } else {
    format!("~/{}", path.display())
  }
}

fn export_to_file(ctx: &Context, path: &str, profile: Option<&str>) -> Result<()> {
  let entries = scan_all_entries_with_profile(ctx)?;

  if entries.is_empty() {
    info("No managed files to export.");
    return Ok(());
  }

  let mut by_filepath: HashMap<PathBuf, Vec<ManagedEntryProfile>> = HashMap::new();
  for entry in entries {
    by_filepath
      .entry(entry.filepath.clone())
      .or_default()
      .push(entry);
  }
  let profiles = Profiles::load(ctx)?;
  let selected = if let Some(profile) = profile {
    let profile = normalize_profile_name(profile);
    by_filepath
      .values()
      .flat_map(|entries| {
        entries
          .iter()
          .filter(|entry| entry.profile == profile)
          .cloned()
      })
      .collect()
  } else {
    effective_entries(&ctx.repo_path, &profiles, &by_filepath)
  };
  let files: Vec<String> = selected
    .into_iter()
    .map(|entry| entry.filepath.display().to_string())
    .collect::<BTreeSet<_>>()
    .into_iter()
    .collect();

  let export = ExportFile { version: 1, files };

  let json = serde_json::to_string_pretty(&export).context("Failed to serialize export")?;
  let output_path = expand_home(path);
  if let Some(parent) = output_path.parent() {
    fs::create_dir_all(parent).context("Failed to create export directory")?;
  }
  fs::write(&output_path, &json).context("Failed to write export file")?;

  println!(
    "Exported {} file(s) to {}",
    export.files.len(),
    output_path.display()
  );
  Ok(())
}

fn import_from_file(ctx: &Context, path: &str) -> Result<()> {
  let input_path = expand_home(path);
  let content = fs::read_to_string(&input_path).context("Failed to read import file")?;
  let export: ExportFile =
    serde_json::from_str(&content).context("Failed to parse import file (invalid JSON)")?;

  if export.version != 1 {
    anyhow::bail!("Unsupported export version: {}", export.version);
  }

  if export.files.is_empty() {
    info("No files in import file.");
    return Ok(());
  }

  let mut created = 0u32;
  let mut skipped = 0u32;
  let mut not_found = 0u32;
  let profiles = Profiles::load(ctx)?;
  let mut logical_files = BTreeSet::new();

  for file in &export.files {
    let logical = storage_to_home_relative(&ctx.repo_path, Path::new(file));
    let logical = normalize_lexically(&logical);
    if logical.as_os_str().is_empty()
      || logical.is_absolute()
      || logical
        .components()
        .any(|component| matches!(component, std::path::Component::ParentDir))
    {
      anyhow::bail!("Invalid HOME-relative path in import file: {file}");
    }
    logical_files.insert(logical);
  }

  for file in &logical_files {
    let file_str = file.display().to_string();
    let repo_file = profiles.resolve(&ctx.repo_path, &file_str);
    let home_file = ctx.home_path.join(file);

    if !repo_file.exists() {
      eprintln!(
        "  Warning: '{}' has no source for the active profile, skipping",
        file.display()
      );
      not_found += 1;
      continue;
    }

    // Create parent directories in $HOME if needed
    if let Some(parent) = home_file.parent()
      && !parent.exists()
    {
      fs::create_dir_all(parent)
        .with_context(|| format!("Failed to create directory: {}", parent.display()))?;
    }

    // Check if symlink already exists and is correct
    if is_symlink(&home_file) && is_symlink_to(&home_file, &repo_file) {
      skipped += 1;
      continue;
    }

    if is_symlink(&home_file) {
      fs::remove_file(&home_file)?;
    } else if home_file.exists() {
      eprintln!(
        "  Warning: '{}' already exists in HOME and is not a symlink, skipping",
        file.display()
      );
      skipped += 1;
      continue;
    }

    create_symlink(&repo_file, &home_file)?;
    created += 1;
  }

  println!(
    "Imported: {} created, {} skipped (already correct), {} not found in repo",
    created, skipped, not_found
  );

  Ok(())
}

#[derive(Default)]
struct TreeNode {
  children: BTreeMap<String, TreeNode>,
}

fn write_tree(entries: &[ManagedEntryProfile], buf: &mut String) -> Result<()> {
  fn insert(root: &mut TreeNode, path: &Path) {
    let mut node = root;
    for component in path.components() {
      let name = component.as_os_str().to_string_lossy().to_string();
      node = node.children.entry(name).or_default();
    }
  }

  fn walk(node: &TreeNode, prefix: &str, buf: &mut String) -> Result<()> {
    let len = node.children.len();
    for (index, (name, child)) in node.children.iter().enumerate() {
      let is_last = index == len - 1;
      let branch = if is_last { "└── " } else { "├── " };
      writeln!(buf, "{prefix}{branch}{name}")?;

      let new_prefix = if is_last {
        format!("{prefix}    ")
      } else {
        format!("{prefix}│   ")
      };
      walk(child, &new_prefix, buf)?;
    }

    Ok(())
  }

  let mut root = TreeNode::default();
  for entry in entries {
    insert(&mut root, &entry.filepath);
  }

  writeln!(buf, "~")?;
  walk(&root, "", buf)
}
