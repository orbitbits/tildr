use anyhow::Result;
use tildr_core::{constants::APP_NAME, context::Context};
use tildr_git::GitIntegration;

use crate::utils::secrets::ignore_secret_sources;

/// Auto-commit changes to the repository if auto-commit is enabled.
pub fn auto_commit(ctx: &Context, msg: &str) {
  if ctx.config.git.auto_commit_enabled()
    && let Err(err) = commit(ctx, msg)
  {
    tildr_ui::warn(&format!("Automatic commit failed: {err}"));
  }
}

/// Auto-commit changes to the repository if auto-commit is enabled and not a dry run.
pub fn auto_commit_dry_run(ctx: &Context, msg: &str, dry_run: bool) {
  if !dry_run {
    auto_commit(ctx, msg);
  }
}

fn commit(ctx: &Context, msg: &str) -> Result<()> {
  ignore_secret_sources(&ctx.repo_path)?;
  GitIntegration::new(ctx.repo_path.clone()).auto_commit(&format!("{APP_NAME}: {msg}"))
}
