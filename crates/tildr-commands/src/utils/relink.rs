use anyhow::Result;
use std::{fs, path::Path};
use tildr_core::context::Context;
use tildr_fs::symlink::create_symlink;

use crate::profile::Profiles;

/// Link the variants that take over after the linked ones were removed.
pub fn link_remaining_variants<'a>(
  ctx: &Context,
  relatives: impl IntoIterator<Item = &'a Path>,
) -> Result<()> {
  let profiles = Profiles::load(ctx)?;

  for relative in relatives {
    let home = ctx.home_path.join(relative);
    let source = profiles.resolve(&ctx.repo_path, &relative.to_string_lossy());

    if source.is_file() && home.symlink_metadata().is_err() {
      if let Some(parent) = home.parent() {
        fs::create_dir_all(parent)?;
      }
      create_symlink(&source, &home)?;
    }
  }
  Ok(())
}
