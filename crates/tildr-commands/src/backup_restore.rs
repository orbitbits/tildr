use anyhow::{Context as _, Result, bail};
use chrono::{DateTime, Local};
use std::{
  fs,
  path::{Path, PathBuf},
  process::Command,
  time::SystemTime,
};
use tildr_core::context::Context;
use tildr_fs::paths::expand_home;
use tildr_ui::{info, success};
use tildr_utils::{confirm::confirm, fs::format_size};

use crate::{
  apply::{ApplyArgs, run as apply},
  utils::local_state::LocalState,
};

struct Backup {
  path: PathBuf,
  modified: SystemTime,
  size: u64,
}

pub fn list(ctx: &Context) -> Result<()> {
  let backups = find(ctx)?;
  if backups.is_empty() {
    info("No backups in HOME. Create one with: tildr backup");
    return Ok(());
  }

  for backup in &backups {
    let date: DateTime<Local> = backup.modified.into();
    println!(
      "{}  {:>9}  {}",
      date.format("%Y-%m-%d %H:%M"),
      format_size(backup.size),
      backup.path.display()
    );
  }
  Ok(())
}

/// Backups with the default name, newest first.
fn find(ctx: &Context) -> Result<Vec<Backup>> {
  let mut backups = Vec::new();
  for entry in fs::read_dir(&ctx.home_path)?.filter_map(Result::ok) {
    let name = entry.file_name();
    let name = name.to_string_lossy();
    if name.starts_with(".dotfiles-backup-") && name.ends_with(".tar.gz") {
      let metadata = entry.metadata()?;
      backups.push(Backup {
        path: entry.path(),
        modified: metadata.modified()?,
        size: metadata.len(),
      });
    }
  }
  backups.sort_by(|left, right| {
    right
      .modified
      .cmp(&left.modified)
      .then_with(|| right.path.cmp(&left.path))
  });
  Ok(backups)
}

pub fn restore(ctx: &Context, file: Option<&str>, to: Option<&str>, force: bool) -> Result<()> {
  let archive = match file {
    Some(file) => expand_home(file),
    None => match find(ctx)?.into_iter().next() {
      Some(backup) => backup.path,
      None => bail!("No backups in HOME. Give the path of the backup file."),
    },
  };
  if !archive.is_file() {
    bail!("Backup not found: {}", archive.display());
  }

  if let Some(to) = to {
    let destination = expand_home(to);
    if destination.symlink_metadata().is_ok() {
      bail!("Destination already exists: {}", destination.display());
    }
    Extracted::new(&archive, &destination)?.move_to(&destination)?;
    success(&format!("Backup extracted to {}", destination.display()));
    return Ok(());
  }

  replace_repository(ctx, &archive, force)
}

fn replace_repository(ctx: &Context, archive: &Path, force: bool) -> Result<()> {
  let extracted = Extracted::new(archive, &ctx.repo_path)?;
  let looks_like_repository = [".tildr", "common", "profiles", ".git"]
    .iter()
    .any(|name| extracted.content.join(name).exists());
  if !looks_like_repository {
    bail!("{} is not a backup made by Tildr", archive.display());
  }

  let exists = ctx.repo_path.symlink_metadata().is_ok();
  let kept = sibling(&ctx.repo_path, "before-restore")?;
  let mut links = Default::default();
  if exists {
    println!("Backup: {}", archive.display());
    println!("The current repository will be kept as {}", kept.display());
    confirm(force, "Replace the repository? [y/N]: ")?;
    LocalState::record_existing_links(ctx)?;
    links = LocalState::load(ctx)?.links;
    fs::rename(&ctx.repo_path, &kept)?;
  }

  if let Err(err) = extracted.move_to(&ctx.repo_path) {
    if exists {
      fs::rename(&kept, &ctx.repo_path)
        .with_context(|| format!("the repository is in {}", kept.display()))?;
    }
    return Err(err);
  }

  // Links of files that the backup does not have must be noticed by `apply`.
  let mut state = LocalState::load(ctx)?;
  state.links.extend(links);
  state.save(ctx)?;

  success(&format!("Repository restored from {}", archive.display()));
  if exists {
    info(&format!("Previous repository: {}", kept.display()));
  }
  apply(ctx, ApplyArgs::default())
}

/// Archive content next to its destination, so that it can be moved in one step.
struct Extracted {
  staging: PathBuf,
  /// The single directory inside the archive.
  content: PathBuf,
}

impl Extracted {
  fn new(archive: &Path, destination: &Path) -> Result<Self> {
    let staging = sibling(destination, "restoring")?;
    let mut builder = fs::DirBuilder::new();
    #[cfg(unix)]
    {
      use std::os::unix::fs::DirBuilderExt;
      builder.mode(0o700);
    }
    builder
      .create(&staging)
      .with_context(|| format!("failed to create {}", staging.display()))?;
    let mut extracted = Self {
      content: staging.clone(),
      staging,
    };

    let status = Command::new("tar")
      .arg("-xzf")
      .arg(archive)
      .arg("-C")
      .arg(&extracted.staging)
      .status()
      .context("failed to run tar")?;
    if !status.success() {
      bail!("{} could not be extracted", archive.display());
    }

    let entries: Vec<_> = fs::read_dir(&extracted.staging)?.collect::<Result<_, _>>()?;
    match entries.as_slice() {
      [entry] if entry.file_type()?.is_dir() => extracted.content = entry.path(),
      _ => bail!("{} is not a backup made by Tildr", archive.display()),
    }
    Ok(extracted)
  }

  fn move_to(&self, destination: &Path) -> Result<()> {
    fs::rename(&self.content, destination)
      .with_context(|| format!("failed to create {}", destination.display()))
  }
}

impl Drop for Extracted {
  fn drop(&mut self) {
    let _ = fs::remove_dir_all(&self.staging);
  }
}

/// A path in the same directory that does not exist yet.
fn sibling(path: &Path, label: &str) -> Result<PathBuf> {
  let name = path
    .file_name()
    .with_context(|| format!("invalid path: {}", path.display()))?
    .to_string_lossy();
  let stamp = Local::now().format("%Y-%m-%d-%H%M%S");
  let base = path.with_file_name(format!("{name}-{label}-{stamp}"));

  let mut candidate = base.clone();
  let mut attempt = 1;
  while candidate.symlink_metadata().is_ok() {
    attempt += 1;
    candidate = PathBuf::from(format!("{}-{attempt}", base.display()));
  }
  Ok(candidate)
}
