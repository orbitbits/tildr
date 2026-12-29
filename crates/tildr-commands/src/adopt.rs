use anyhow::{Context as _, Result, bail};
use std::{collections::BTreeMap, fs, path::PathBuf, time::SystemTime};
use tildr_core::context::Context;
use tildr_crypto::EncryptManifest;
use tildr_fs::symlink::create_symlink;
use tildr_git::GitIntegration;
use tildr_repo::ManagedEntry;
use tildr_ui::{
  output::{ActionLog, print_actions},
  success,
};
use tildr_utils::{
  confirm::confirm,
  fs::move_file,
  ops::{HomeState, ManagedPathOp, discard},
};

use crate::utils::{
  auto_commit::auto_commit,
  local_state::LocalState,
  target::{ResolvedTarget, resolve_target, scan_effective_entries},
};

pub struct AdoptArgs {
  pub targets: Vec<String>,
  pub all: bool,
  pub dry_run: bool,
  pub force: bool,
}

pub fn run(ctx: &Context, args: AdoptArgs) -> Result<()> {
  let files = select(ctx, &args)?;
  if files.is_empty() {
    success("Nothing to adopt: HOME already uses the repository versions");
    return Ok(());
  }

  let mut changed = Vec::new();
  for entry in &files {
    if fs::read(ctx.home_path.join(&entry.relative))? != fs::read(&entry.repo_path)? {
      changed.push(entry.relative.display().to_string());
    }
  }

  if args.dry_run {
    print_adopted(&files, "Would adopt");
    return Ok(());
  }
  if !changed.is_empty() && !args.force {
    println!("The HOME version will replace the repository version of:");
    for file in &changed {
      println!("  ~/{file}");
    }
    confirm(false, "Continue? [y/N]: ")?;
  }

  let git = GitIntegration::new(ctx.repo_path.clone());
  let mut state = LocalState::load(ctx)?;
  for entry in &files {
    adopt(ctx, &git, entry)?;
    state.links.insert(entry.relative.clone());
  }
  state.save(ctx)?;

  print_adopted(&files, "Adopted");
  auto_commit(
    ctx,
    &match files.as_slice() {
      [entry] => format!("adopt {}", entry.relative.display()),
      files => format!("adopt {} files", files.len()),
    },
  );
  Ok(())
}

/// Managed files with a version of their own in HOME.
fn select(ctx: &Context, args: &AdoptArgs) -> Result<Vec<ManagedEntry>> {
  if args.all {
    return Ok(
      scan_effective_entries(ctx)?
        .into_iter()
        .filter(|entry| home_state(ctx, entry) == HomeState::Unmanaged && has_content(ctx, entry))
        .collect(),
    );
  }

  let mut files: BTreeMap<PathBuf, ManagedEntry> = BTreeMap::new();
  for target in &args.targets {
    let (entries, single) = match resolve_target(ctx, Some(target.clone()), None)? {
      ResolvedTarget::File(entry) => (vec![entry], true),
      ResolvedTarget::Dir { entries, .. } => (entries, false),
      ResolvedTarget::Interactive => (Vec::new(), false),
    };
    for entry in entries {
      let state = home_state(ctx, &entry);
      if state == HomeState::Unmanaged && has_content(ctx, &entry) {
        files.insert(entry.relative.clone(), entry);
      } else if single && matches!(state, HomeState::Absent | HomeState::Unmanaged) {
        bail!(
          "~/{} is not a regular file in HOME, so there is nothing to adopt.",
          entry.relative.display()
        );
      } else if single && state == HomeState::LinkedToOther {
        bail!(
          "~/{} is a link to another file of the repository. Run `tildr apply` to correct it.",
          entry.relative.display()
        );
      }
    }
  }
  Ok(files.into_values().collect())
}

fn home_state(ctx: &Context, entry: &ManagedEntry) -> HomeState {
  ManagedPathOp::new(
    &ctx.home_path.join(&entry.relative),
    &entry.repo_path,
    &ctx.repo_path,
  )
  .home_state()
}

/// Whether HOME holds a regular file, and not a directory or a foreign link.
fn has_content(ctx: &Context, entry: &ManagedEntry) -> bool {
  ctx
    .home_path
    .join(&entry.relative)
    .symlink_metadata()
    .is_ok_and(|metadata| metadata.is_file())
}

fn adopt(ctx: &Context, git: &GitIntegration, entry: &ManagedEntry) -> Result<()> {
  let home = ctx.home_path.join(&entry.relative);

  // A committed version can be recovered from the history; others go to the trash.
  if fs::read(&home)? != fs::read(&entry.repo_path)? && !git.is_committed(&entry.repo_path) {
    discard(&entry.repo_path)?;
  }
  move_file(&home, &entry.repo_path)
    .with_context(|| format!("failed to take ~/{}", entry.relative.display()))?;
  create_symlink(&entry.repo_path, &home).with_context(|| {
    format!(
      "~/{} is now in the repository, but could not be linked. Run `tildr apply`.",
      entry.relative.display()
    )
  })?;

  // The bundle is compared by date, and the HOME version may be older than it.
  let registered = EncryptManifest::new(&ctx.repo_path)
    .entries()?
    .iter()
    .any(|secret| entry.relative.starts_with(secret));
  if registered {
    fs::File::options()
      .write(true)
      .open(&entry.repo_path)?
      .set_modified(SystemTime::now())?;
  }
  Ok(())
}

fn print_adopted(files: &[ManagedEntry], action: &str) {
  let actions: Vec<ActionLog> = files
    .iter()
    .map(|entry| ActionLog {
      action: action.to_string(),
      file: entry.relative.display().to_string(),
    })
    .collect();
  print_actions(&actions, false);
}
