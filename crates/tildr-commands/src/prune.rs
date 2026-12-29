use anyhow::Result;
use std::{
  collections::BTreeSet,
  fs,
  path::{Path, PathBuf},
};
use tildr_core::context::Context;
use tildr_fs::symlink::is_symlink_within;
use tildr_ui::{
  output::{ActionLog, print_actions},
  success,
};
use walkdir::WalkDir;

use crate::{
  profile::Profiles,
  utils::{local_state::LocalState, target::scan_all_entries},
};

pub fn run(ctx: &Context, dry_run: bool, deep: bool) -> Result<()> {
  let mut state = LocalState::load(ctx)?;
  let orphans = find_orphans(ctx, &state, deep)?;

  if orphans.is_empty() {
    success("No orphaned links found");
    return Ok(());
  }

  let mut actions = Vec::new();
  for relative in &orphans {
    if !dry_run {
      fs::remove_file(ctx.home_path.join(relative))?;
      state.links.remove(relative);
    }
    actions.push(ActionLog {
      action: if dry_run { "Would remove" } else { "Removed" }.to_string(),
      file: relative.display().to_string(),
    });
  }
  if !dry_run {
    state.save(ctx)?;
  }

  print_actions(&actions, false);
  let label = if dry_run {
    "would be removed"
  } else {
    "removed"
  };
  success(&format!("{} orphaned link(s) {label}", orphans.len()));
  Ok(())
}

/// Links into the repository whose file is gone, relative to HOME. Files with
/// another variant are left to `tildr apply`, which links them again.
fn find_orphans(ctx: &Context, state: &LocalState, deep: bool) -> Result<BTreeSet<PathBuf>> {
  let mut found: BTreeSet<PathBuf> = state.links.clone();

  if deep {
    let walker = WalkDir::new(&ctx.home_path)
      .into_iter()
      .filter_entry(|entry| entry.path() != ctx.repo_path);
    found.extend(
      walker
        .filter_map(Result::ok)
        .filter(|entry| entry.path_is_symlink())
        .filter_map(|entry| relative_to_home(ctx, entry.path())),
    );
  } else {
    // Links made by older versions are not recorded, but sit next to others.
    let mut directories = BTreeSet::from([PathBuf::new()]);
    for relative in scan_all_entries(ctx)?
      .iter()
      .map(|entry| &entry.relative)
      .chain(&state.links)
    {
      directories.extend(relative.ancestors().skip(1).map(Path::to_path_buf));
    }
    for directory in directories {
      let Ok(entries) = fs::read_dir(ctx.home_path.join(directory)) else {
        continue;
      };
      found.extend(
        entries
          .filter_map(Result::ok)
          .filter_map(|entry| relative_to_home(ctx, &entry.path())),
      );
    }
  }

  let profiles = Profiles::load(ctx)?;
  found.retain(|relative| {
    let home = ctx.home_path.join(relative);
    is_symlink_within(&home, &ctx.repo_path)
      && !home.exists()
      && !profiles
        .resolve(&ctx.repo_path, &relative.to_string_lossy())
        .is_file()
  });
  Ok(found)
}

fn relative_to_home(ctx: &Context, path: &Path) -> Option<PathBuf> {
  path
    .strip_prefix(&ctx.home_path)
    .ok()
    .map(Path::to_path_buf)
}
