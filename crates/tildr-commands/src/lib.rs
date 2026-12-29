mod add;
mod adopt;
mod apply;
mod backup;
mod backup_restore;
mod cat;
mod clean;
mod complete;
mod config;
mod del;
mod diff;
pub mod doctor;
mod edit;
mod exclude;
mod git;
mod group;
mod hook;
mod import;
mod info;
mod init;
mod list;
mod log;
mod mv;
mod open;
mod profile;
mod profile_match;
mod prune;
mod repo;
mod restore;
mod secret;
mod snapshot;
mod source_path;
pub mod stats;
mod status;
mod suggest;
pub mod sync;
mod undo;
mod unlink;
mod utils;
mod why;

use anyhow::Result;
use tildr_core::context::Context;
use tildr_domain::{BackupMode, Commands};

pub fn dispatch(cmd: Commands) -> Result<()> {
  match &cmd {
    Commands::Init {
      repo,
      no_git,
      force,
      quiet,
    } => init::run(init::InitArgs {
      repo: repo.clone(),
      no_git: *no_git,
      force: *force,
      quiet: *quiet,
    }),

    Commands::Completions { shell } => tildr_cli::completions::generate_completions(shell),

    Commands::Import {
      url,
      dest,
      force,
      quiet,
      dry_run,
    } => import::run(import::ImportArgs {
      url: url.clone(),
      dest: dest.clone(),
      force: *force,
      quiet: *quiet,
      dry_run: *dry_run,
    }),

    Commands::Config { mode } => config::run(mode),

    Commands::Complete { kind, word } => {
      complete::run(*kind, word);
      Ok(())
    }

    _ => {
      let ctx = Context::load()?;
      dispatch_with_ctx(&cmd, &ctx)
    }
  }
}

fn dispatch_with_ctx(cmd: &Commands, ctx: &Context) -> Result<()> {
  match cmd {
    Commands::Init { .. } => unreachable!(),
    Commands::Completions { .. } => unreachable!(),
    Commands::Import { .. } => unreachable!(),
    Commands::Config { .. } | Commands::Complete { .. } => unreachable!(),

    Commands::Add {
      paths,
      profile,
      force,
      dry_run,
      quiet,
      nolink,
      secret,
      allow_secrets,
    } => add::run(
      ctx,
      add::AddArgs {
        paths: paths.clone(),
        profile: profile.clone(),
        force: *force,
        dry_run: *dry_run,
        quiet: *quiet,
        nolink: *nolink,
        secret: *secret,
        allow_secrets: *allow_secrets,
      },
    ),

    Commands::Restore {
      targets,
      profile,
      all,
      dry_run,
      quiet,
      force,
    } => restore::run(
      ctx,
      targets.clone(),
      restore::RestoreArgs {
        profile: profile.clone(),
        all: *all,
        dry_run: *dry_run,
        quiet: *quiet,
        force: *force,
      },
    ),

    Commands::Unlink {
      targets,
      profile,
      all,
      dry_run,
      quiet,
      force,
    } => unlink::run(
      ctx,
      targets.clone(),
      *all,
      unlink::UnlinkArgs {
        profile: profile.clone(),
        dry_run: *dry_run,
        quiet: *quiet,
        force: *force,
      },
    ),

    Commands::List {
      tree,
      long,
      source,
      export,
      import,
      less,
      json,
      profile,
    } => list::run(
      ctx,
      list::ListArgs {
        tree: *tree,
        long: *long,
        source: *source,
        export: export.clone(),
        import: import.clone(),
        less: *less,
        json: *json,
        profile: profile.clone(),
      },
    ),

    Commands::Apply {
      check,
      dry_run,
      force,
      verbose,
      quiet,
      json,
      no_hooks,
    } => apply::run(
      ctx,
      apply::ApplyArgs {
        check: *check,
        dry_run: *dry_run,
        force: *force,
        verbose: *verbose,
        quiet: *quiet,
        json: *json,
        no_hooks: *no_hooks,
      },
    ),

    Commands::Clean { dry_run, quiet } => clean::run(
      ctx,
      clean::CleanArgs {
        dry_run: *dry_run,
        quiet: *quiet,
      },
    ),

    Commands::Repo { mode } => repo::run(ctx, repo::RepoArgs { mode: mode.clone() }),

    Commands::Cat {
      target,
      less,
      profile,
    } => cat::run(
      ctx,
      cat::CatArgs {
        target: target.clone(),
        less: *less,
        profile: profile.clone(),
      },
    ),

    Commands::Status {
      json,
      counter,
      all,
      less,
      profile,
    } => status::run(
      ctx,
      status::StatusArgs {
        json: *json,
        counter: *counter,
        all: *all,
        less: *less,
        profile: profile.clone(),
      },
    ),

    Commands::Doctor { fix, json } => doctor::run(ctx, *fix, *json),

    Commands::Edit { target, profile } => edit::run(
      ctx,
      edit::EditArgs {
        target: target.clone(),
        profile: profile.clone(),
      },
    ),
    Commands::Del {
      target,
      profile,
      all,
      dry_run,
      quiet,
      force,
      purge,
    } => del::run(
      ctx,
      target.clone(),
      del::DelArgs {
        profile: profile.clone(),
        all: *all,
        dry_run: *dry_run,
        quiet: *quiet,
        force: *force,
        purge: *purge,
      },
    ),
    Commands::Git { mode } => git::run(ctx, git::GitArgs { mode: mode.clone() }),
    Commands::Info { mode } => info::run(ctx, info::InfoArgs { mode: mode.clone() }),
    Commands::Sync {
      dry_run,
      quiet,
      force,
      no_hooks,
    } => sync::run(
      ctx,
      sync::SyncArgs {
        dry_run: *dry_run,
        quiet: *quiet,
        force: *force,
        no_hooks: *no_hooks,
      },
    ),
    Commands::Mv {
      source,
      dest,
      dry_run,
      quiet,
    } => mv::run(
      ctx,
      mv::MvArgs {
        source: source.clone(),
        dest: dest.clone(),
        dry_run: *dry_run,
        quiet: *quiet,
      },
    ),
    Commands::Secret { mode } => secret::run(ctx, mode.clone()),
    Commands::Exclude { mode } => exclude::run(ctx, mode.clone()),
    Commands::Open => open::run(ctx),
    Commands::Stats { json } => stats::run(ctx, *json),
    Commands::Backup { mode } => match mode {
      BackupMode::Create { output } => backup::run(ctx, output),
      BackupMode::List => backup_restore::list(ctx),
      BackupMode::Restore { file, to, force } => {
        backup_restore::restore(ctx, file.as_deref(), to.as_deref(), *force)
      }
    },
    Commands::Suggest { add } => suggest::run(ctx, *add),
    Commands::Snapshot { output } => snapshot::run(ctx, output),
    Commands::SourcePath { target, profile } => source_path::run(
      ctx,
      source_path::SourcePathArgs {
        target: target.clone(),
        profile: profile.clone(),
      },
    ),
    Commands::Group { mode } => group::run(ctx, mode),
    Commands::Profile { mode } => profile::run(ctx, mode),
    Commands::Diff {
      target,
      profiles,
      less,
    } => diff::run(
      ctx,
      diff::DiffArgs {
        target: target.clone(),
        profiles: profiles.clone(),
        less: *less,
      },
    ),
    Commands::Adopt {
      targets,
      all,
      dry_run,
      force,
    } => adopt::run(
      ctx,
      adopt::AdoptArgs {
        targets: targets.clone(),
        all: *all,
        dry_run: *dry_run,
        force: *force,
      },
    ),
    Commands::Prune { dry_run, deep } => prune::run(ctx, *dry_run, *deep),
    Commands::Undo { dry_run, force } => undo::run(ctx, *dry_run, *force),
    Commands::Log {
      target,
      limit,
      patch,
      less,
    } => log::run(
      ctx,
      log::LogArgs {
        target: target.clone(),
        limit: *limit,
        patch: *patch,
        less: *less,
      },
    ),
    Commands::Why { target, json } => why::run(ctx, target, *json),
    Commands::Hook { mode } => hook::run(ctx, mode),
  }
}

#[cfg(test)]
mod tests;
