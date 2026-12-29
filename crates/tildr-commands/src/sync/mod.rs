mod git;
mod output;
pub mod scenario;

use self::git::RepoGit;
use self::output::{print_conflict_message, print_dry_run};
use self::scenario::{MergeCheck, SyncScenario, classify_sync_scenario, plural};
use anyhow::{Result, bail};
use std::io::IsTerminal;
use tildr_core::{constants::APP_NAME, context::Context};
use tildr_crypto::{BundleState, EncryptManifest, GpgIntegration, detect_gpg_available};
use tildr_domain::HookEvent;
use tildr_git::GitIntegration;
use tildr_ui::{success, warn};
use tildr_utils::confirm::confirm;

use crate::{
  hook,
  utils::{local_state::LocalState, secrets::ignore_secret_sources},
};

#[derive(Default)]
pub struct SyncArgs {
  pub dry_run: bool,
  pub quiet: bool,
  pub force: bool,
  pub no_hooks: bool,
}

pub fn run(ctx: &Context, args: SyncArgs) -> Result<()> {
  if ctx.config.git.enable == Some(false) {
    bail!("Git operations are disabled in config");
  }

  if !ctx.config.git.available {
    bail!(
      "Git is not available. Run `{} init` again after installing git",
      APP_NAME
    );
  }

  if !ctx.repo_path.exists() {
    bail!("Repository not found: {}", ctx.repo_path.display());
  }

  let git = RepoGit::new(&ctx.repo_path);
  if let Some(operation) = GitIntegration::new(ctx.repo_path.clone()).unfinished_operation()? {
    bail!(
      "{operation} in {}. Finish it with git, commit, and run `{APP_NAME} sync` again.",
      ctx.config.core.repo
    );
  }

  let branch = git.current_branch()?;
  if !args.dry_run {
    refresh_secrets(ctx, &git)?;
  }
  let would_auto_commit = prepare_auto_commit(ctx, &git, args.dry_run, args.quiet)?;
  let tracking = git.tracking_branch(&branch, &ctx.config.git)?;

  git.fetch(&tracking.remote)?;

  // A new remote does not have the branch yet: everything local is pushed.
  let (local_ahead, remote_ahead) = if git.has_remote_branch(&tracking)? {
    (
      git.count_commits(&format!("{}..HEAD", tracking.upstream_ref()))?,
      git.count_commits(&format!("HEAD..{}", tracking.upstream_ref()))?,
    )
  } else {
    (git.count_commits("HEAD")?, 0)
  };

  let scenario = classify_sync_scenario(local_ahead, remote_ahead);

  if args.dry_run {
    print_dry_run(ctx, &tracking, scenario, would_auto_commit, args.quiet);
    return Ok(());
  }

  if remote_ahead > 0 {
    LocalState::record_existing_links(ctx)?;
  }

  let bundle_before = git.stored_bundle();

  match scenario {
    SyncScenario::UpToDate => {
      if !args.quiet {
        success("Already up to date");
      }
    }
    SyncScenario::PushOnly { local_ahead } => {
      git.push(&tracking, args.force)?;

      if !args.quiet {
        success(&format!(
          "Pushed {} commit{} to remote",
          local_ahead,
          plural(local_ahead)
        ));
      }
    }
    SyncScenario::PullOnly { remote_ahead } => {
      git.fast_forward_merge(&tracking.upstream_ref())?;
      after_pull(ctx, &args, bundle_before.as_deref())?;

      if !args.quiet {
        success(&format!(
          "Pulled {} commit{} from remote",
          remote_ahead,
          plural(remote_ahead)
        ));
      }
    }
    SyncScenario::Diverged {
      local_ahead: _,
      remote_ahead,
    } => match match git.simulate_merge(&tracking.upstream_ref()) {
      Ok(result) => Ok(result),
      Err(err) => {
        let _ = git.merge_abort();
        Err(err)
      }
    }? {
      MergeCheck::Clean => {
        if let Err(err) = git.commit_merge(&tracking) {
          let _ = git.merge_abort();
          return Err(err);
        }

        after_pull(ctx, &args, bundle_before.as_deref())?;

        let pushed = git.count_commits(&format!("{}..HEAD", tracking.upstream_ref()))?;
        git.push(&tracking, args.force)?;

        if !args.quiet {
          success(&format!(
            "Pulled {} commit{} from remote",
            remote_ahead,
            plural(remote_ahead)
          ));
          success(&format!(
            "Pushed {} commit{} to remote",
            pushed,
            plural(pushed)
          ));
        }
      }
      MergeCheck::Conflicted(files) => {
        let _ = git.merge_abort();
        print_conflict_message(ctx, &tracking, &files);
        bail!("Sync failed due to merge conflicts");
      }
    },
  }

  Ok(())
}

fn prepare_auto_commit(
  ctx: &Context,
  git: &RepoGit<'_>,
  dry_run: bool,
  quiet: bool,
) -> Result<bool> {
  if !ctx.config.git.auto_commit_enabled() {
    return Ok(false);
  }

  if dry_run {
    return git.has_worktree_changes();
  }

  ignore_secret_sources(&ctx.repo_path)?;
  git.add_all()?;
  if !git.has_staged_changes()? {
    return Ok(false);
  }

  git.commit(&format!("{}: sync local changes", APP_NAME))?;
  if !quiet {
    success("Committed local changes before sync");
  }

  Ok(true)
}

fn after_pull(ctx: &Context, args: &SyncArgs, bundle_before: Option<&str>) -> Result<()> {
  crate::apply::run(
    ctx,
    crate::apply::ApplyArgs {
      quiet: args.quiet,
      no_hooks: args.no_hooks,
      ..Default::default()
    },
  )?;

  let bundle = RepoGit::new(&ctx.repo_path).stored_bundle();
  if bundle.is_some() && bundle.as_deref() != bundle_before {
    offer_decryption(ctx, args.quiet)?;
  }
  if !args.no_hooks {
    hook::trigger(ctx, HookEvent::Sync, args.quiet);
  }
  Ok(())
}

/// Another machine changed the secrets. HOME still has the old versions, and
/// encrypting them again would replace the new ones.
fn offer_decryption(ctx: &Context, quiet: bool) -> Result<()> {
  let interactive = !quiet && std::io::stdin().is_terminal() && detect_gpg_available();
  if interactive
    && confirm(
      false,
      "Another machine changed the encrypted secrets. Decrypt them now? [y/N]: ",
    )
    .is_ok()
  {
    if let Err(err) = crate::secret::decrypt_bundle(ctx, false) {
      warn(&format!("The secrets were not restored: {err:#}"));
    }
    return Ok(());
  }
  warn(&format!(
    "The encrypted secrets changed on another machine. Run `{APP_NAME} secret decrypt` before editing them here."
  ));
  Ok(())
}

/// Rebuild the encrypted bundle when a registered file changed on this machine.
fn refresh_secrets(ctx: &Context, git: &RepoGit<'_>) -> Result<()> {
  let entries = EncryptManifest::new(&ctx.repo_path).entries()?;
  if entries.is_empty() {
    return Ok(());
  }

  let gpg = GpgIntegration::new(&ctx.repo_path);
  match gpg.bundle_state(&entries, &ctx.home_path)? {
    BundleState::Current => {}
    BundleState::Incomplete(missing) => warn(&format!(
      "The encrypted bundle was kept as it is: {} not in HOME ({}). Run `{APP_NAME} secret decrypt` to restore.",
      if missing.len() == 1 {
        "1 file is".to_string()
      } else {
        format!("{} files are", missing.len())
      },
      missing.join(", ")
    )),
    BundleState::Stale if !detect_gpg_available() => {
      warn("gpg not found, so the encrypted bundle was not updated");
    }
    BundleState::Stale => {
      crate::secret::encrypt_bundle(ctx, &gpg, &entries)?;
      // Without auto-commit, commit the bundle alone and nothing else.
      if !ctx.config.git.auto_commit_enabled() {
        git.commit_paths(
          &format!("{APP_NAME}: secret: re-encrypt before sync"),
          &GpgIntegration::tracked_files(),
        )?;
      }
    }
  }
  Ok(())
}
