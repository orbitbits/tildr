//! State of this machine, kept in `.tildr/local.json` and never committed.

use anyhow::{Context as _, Result};
use serde::{Deserialize, Serialize};
use std::{
  collections::BTreeSet,
  fs, io,
  path::{Path, PathBuf},
};
use tildr_core::context::Context;
use tildr_fs::{symlink::is_symlink_within, utils::write_atomic};
use tildr_utils::fs::{ensure_local_files_ignored, tildr_dir};

use super::target::scan_all_entries_with_profile;

#[derive(Debug, Default, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct LocalState {
  /// Profile chosen on this machine. Absent until a choice is made, which is
  /// different from choosing no profile.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub profile: Option<ProfileChoice>,
  /// HOME-relative paths that Tildr linked, to notice links whose source left
  /// the repository.
  pub links: BTreeSet<PathBuf>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProfileChoice {
  pub active: Option<String>,
}

fn path(repo_path: &Path) -> PathBuf {
  tildr_dir(repo_path).join("local.json")
}

impl LocalState {
  pub fn load(ctx: &Context) -> Result<Self> {
    let data = match fs::read_to_string(path(&ctx.repo_path)) {
      Ok(data) => data,
      Err(err) if err.kind() == io::ErrorKind::NotFound => return Ok(Self::default()),
      Err(err) => return Err(err).context("Failed to read .tildr/local.json"),
    };
    serde_json::from_str(&data).context("Failed to parse .tildr/local.json")
  }

  pub fn save(&self, ctx: &Context) -> Result<()> {
    ensure_local_files_ignored(&ctx.repo_path)?;
    let data = serde_json::to_string_pretty(self).context("Failed to serialize local state")?;
    write_atomic(&path(&ctx.repo_path), data)
  }

  /// Record the links that exist now. Needed before a pull, because links made
  /// by older versions are not recorded yet and their source may go away.
  pub fn record_existing_links(ctx: &Context) -> Result<()> {
    let mut state = Self::load(ctx)?;
    let known = state.links.len();
    let linked = scan_all_entries_with_profile(ctx)?
      .into_iter()
      .map(|entry| entry.filepath)
      .filter(|relative| is_symlink_within(&ctx.home_path.join(relative), &ctx.repo_path));
    state.links.extend(linked);

    if state.links.len() != known {
      state.save(ctx)?;
    }
    Ok(())
  }

  /// Recorded links whose source no longer exists in the repository.
  pub fn orphans(&self, ctx: &Context) -> Vec<PathBuf> {
    self
      .links
      .iter()
      .filter(|relative| {
        let home = ctx.home_path.join(relative);
        is_symlink_within(&home, &ctx.repo_path) && !home.exists()
      })
      .cloned()
      .collect()
  }
}
