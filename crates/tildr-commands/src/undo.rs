//! Undo through `git revert`, which keeps the history that other machines have.

use anyhow::{Context as _, Result, bail};
use std::{
  collections::HashSet,
  fs,
  path::{Path, PathBuf},
};
use tildr_core::{constants::APP_NAME, context::Context};
use tildr_fs::{
  symlink::{create_symlink, is_symlink, is_symlink_within},
  utils::write_atomic_with_mode,
};
use tildr_git::GitIntegration;
use tildr_ui::{info, success};
use tildr_utils::{confirm::confirm, fs::ensure_local_files_ignored};

use crate::{
  apply::{ApplyArgs, run as apply},
  profile::Profiles,
  utils::{local_state::LocalState, target::storage_to_home_relative},
};

const REVERT_NOTE: &str = "This reverts commit ";

pub fn run(ctx: &Context, dry_run: bool, force: bool) -> Result<()> {
  let git = GitIntegration::new(ctx.repo_path.clone());
  if !git.is_git_repo() {
    bail!("The Tildr repository is not under Git, so there is nothing to undo.");
  }
  if let Some(operation) = git.unfinished_operation()? {
    bail!("{operation}; finish it with `{APP_NAME} git` first");
  }

  let history = git.stdout(&["log", "--format=%H%x1f%P%x1f%s%x1f%b%x1e"])?;
  let commit = last_operation(&history)?;
  let changes = Changes::read(&git, commit.hash)?;
  if changes.touches_secrets {
    bail!(
      "'{}' changed the encrypted secrets, and undoing it could put plaintext in Git. Use `{APP_NAME} secret` instead.",
      commit.subject
    );
  }

  println!("Operation: {}", commit.subject);
  for line in &changes.summary {
    println!("  {line}");
  }
  if dry_run {
    info("Nothing was changed (dry run)");
    return Ok(());
  }
  confirm(force, "Undo it? [y/N]: ")?;

  LocalState::record_existing_links(ctx)?;
  let removed = changes.read_removed(ctx)?;

  if let Err(err) = git.stdout(&["revert", "--no-edit", commit.hash]) {
    if git.unfinished_operation()?.is_some() {
      git.stdout(&["revert", "--abort"])?;
    }
    return Err(err).context(
      "the operation was not undone. Files that changed since then have to be committed or restored first",
    );
  }

  // The revert may remove the ignore file that keeps local state out of Git.
  ensure_local_files_ignored(&ctx.repo_path)?;
  give_back_to_home(ctx, &removed)?;
  replace_equal_copies(ctx, &changes.returned)?;
  apply(
    ctx,
    ApplyArgs {
      quiet: true,
      ..Default::default()
    },
  )?;
  success(&format!("Undone: {}", commit.subject));

  for relative in &changes.returned {
    let home = ctx.home_path.join(relative);
    if home.exists() && !is_symlink(&home) {
      info(&format!(
        "~/{0} was kept because it differs from the repository. Compare with `{APP_NAME} diff {0}`.",
        relative.display()
      ));
    }
  }
  Ok(())
}

#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Commit<'a> {
  pub hash: &'a str,
  pub subject: &'a str,
}

/// The newest Tildr commit that was not undone yet.
pub(crate) fn last_operation(history: &str) -> Result<Commit<'_>> {
  let mut undone = HashSet::new();

  for record in history.split('\x1e') {
    let mut fields = record.trim_start().splitn(4, '\x1f');
    let (Some(hash), Some(parents), Some(subject), Some(body)) =
      (fields.next(), fields.next(), fields.next(), fields.next())
    else {
      continue;
    };

    let reverted = body
      .lines()
      .find_map(|line| line.strip_prefix(REVERT_NOTE))
      .map(|hash| hash.trim_end_matches('.'));
    if let Some(reverted) = reverted {
      // An undone revert brings its commit back.
      if !undone.contains(hash) {
        undone.insert(reverted);
      }
      continue;
    }
    if undone.contains(hash) {
      continue;
    }

    if !subject.starts_with(&format!("{APP_NAME}: ")) || parents.contains(' ') {
      bail!(
        "The last change was not made by Tildr: '{subject}'. Use `{APP_NAME} git revert` to undo it."
      );
    }
    if parents.is_empty() {
      bail!("'{subject}' is the first commit of the repository and cannot be undone.");
    }
    return Ok(Commit { hash, subject });
  }
  bail!("There is no Tildr operation to undo.")
}

/// Files of the commit, from the point of view of undoing it.
struct Changes {
  summary: Vec<String>,
  /// Storage paths that the commit added.
  added: Vec<PathBuf>,
  /// HOME paths whose source comes back.
  returned: Vec<PathBuf>,
  touches_secrets: bool,
}

impl Changes {
  fn read(git: &GitIntegration, hash: &str) -> Result<Self> {
    let output = git.stdout(&[
      "diff-tree",
      "-r",
      "-z",
      "-M",
      "--no-commit-id",
      "--name-status",
      hash,
    ])?;
    let mut changes = Self {
      summary: Vec::new(),
      added: Vec::new(),
      returned: Vec::new(),
      touches_secrets: false,
    };

    let mut fields = output.split('\0').filter(|field| !field.is_empty());
    while let Some(status) = fields.next() {
      let Some(path) = fields.next() else { break };
      changes.touches_secrets |= path.starts_with(".tildr/encrypted");
      let managed = !is_control_file(path);
      let logical = || storage_to_home_relative(&git.repo_path, Path::new(path));

      changes.summary.push(match status.chars().next() {
        Some('A') => {
          if managed {
            changes.added.push(PathBuf::from(path));
          }
          format!("added    {path}")
        }
        Some('D') => {
          if managed {
            changes.returned.push(logical());
          }
          format!("removed  {path}")
        }
        Some('R') => {
          if managed {
            changes.returned.push(logical());
          }
          format!("moved    {path} -> {}", fields.next().unwrap_or_default())
        }
        _ => format!("changed  {path}"),
      });
    }
    Ok(changes)
  }

  /// Content of the files that the undo takes out of the repository.
  fn read_removed(&self, ctx: &Context) -> Result<Vec<RemovedFile>> {
    let mut removed = Vec::new();
    for path in &self.added {
      let source = ctx.repo_path.join(path);
      let Ok(metadata) = source.symlink_metadata() else {
        continue;
      };
      if metadata.is_file() {
        removed.push(RemovedFile {
          relative: storage_to_home_relative(&ctx.repo_path, path),
          content: fs::read(&source)?,
          mode: file_mode(&metadata),
        });
      }
    }
    Ok(removed)
  }
}

struct RemovedFile {
  relative: PathBuf,
  content: Vec<u8>,
  mode: u32,
}

fn is_control_file(path: &str) -> bool {
  path == ".gitignore"
    || path == ".tildrignore"
    || [".tildr/", ".github/"]
      .iter()
      .any(|directory| path.starts_with(directory))
}

/// Undoing `add` leaves the user without the file unless HOME gets it back.
fn give_back_to_home(ctx: &Context, removed: &[RemovedFile]) -> Result<()> {
  let profiles = Profiles::load(ctx)?;
  for file in removed {
    let home = ctx.home_path.join(&file.relative);
    let replaced = profiles
      .resolve(&ctx.repo_path, &file.relative.to_string_lossy())
      .is_file();
    let dangling = is_symlink_within(&home, &ctx.repo_path) && !home.exists();
    if replaced || (home.symlink_metadata().is_ok() && !dangling) {
      continue;
    }

    if dangling {
      fs::remove_file(&home)?;
    }
    if let Some(parent) = home.parent() {
      fs::create_dir_all(parent)?;
    }
    write_atomic_with_mode(&home, &file.content, file.mode).with_context(|| {
      format!(
        "failed to return ~/{} to HOME; its content is in the Git history",
        file.relative.display()
      )
    })?;
  }
  Ok(())
}

/// Undoing `restore` leaves a regular file equal to the source: link it again.
fn replace_equal_copies(ctx: &Context, returned: &[PathBuf]) -> Result<()> {
  let profiles = Profiles::load(ctx)?;
  for relative in returned {
    let home = ctx.home_path.join(relative);
    let source = profiles.resolve(&ctx.repo_path, &relative.to_string_lossy());
    let regular = home
      .symlink_metadata()
      .is_ok_and(|metadata| metadata.is_file());
    if regular
      && source.is_file()
      && home.canonicalize()? != source.canonicalize()?
      && fs::read(&home)? == fs::read(&source)?
    {
      fs::remove_file(&home)?;
      create_symlink(&source, &home)?;
    }
  }
  Ok(())
}

#[cfg(unix)]
fn file_mode(metadata: &fs::Metadata) -> u32 {
  use std::os::unix::fs::PermissionsExt;
  metadata.permissions().mode() & 0o777
}

#[cfg(not(unix))]
fn file_mode(_metadata: &fs::Metadata) -> u32 {
  0o600
}
