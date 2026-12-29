use super::{
  CliCommands,
  backup::CliBackupMode,
  config::CliConfigMode,
  hook::{CliHookEvent, CliHookMode},
  info::CliInfoMode,
  secret::CliSecretMode,
};
use crate::commands::{
  exclude::CliExcludeMode, git::CliGitMode, group::CliGroupMode, profile::CliProfileMode,
  repo::CliRepoMode,
};
use tildr_domain::{
  BackupMode, Commands, ConfigMode, ExcludeMode, GitMode, GroupMode, HookEvent, HookMode, InfoMode,
  ProfileMode, RepoMode, SecretMode,
};

impl From<CliCommands> for Commands {
  fn from(value: CliCommands) -> Self {
    match value {
      CliCommands::Init(cmd) => Commands::Init {
        repo: cmd.repo,
        no_git: cmd.no_git,
        force: cmd.force,
        quiet: cmd.quiet,
      },

      CliCommands::Add(cmd) => Commands::Add {
        paths: cmd.paths,
        profile: cmd.profile,
        force: cmd.force,
        dry_run: cmd.dry_run,
        quiet: cmd.quiet,
        nolink: cmd.nolink,
        secret: cmd.secret,
        allow_secrets: cmd.allow_secrets,
      },

      CliCommands::Restore(cmd) => Commands::Restore {
        targets: cmd.targets,
        profile: cmd.profile,
        all: cmd.all,
        dry_run: cmd.dry_run,
        quiet: cmd.quiet,
        force: cmd.force,
      },

      CliCommands::Unlink(cmd) => Commands::Unlink {
        targets: cmd.targets,
        profile: cmd.profile,
        all: cmd.all,
        dry_run: cmd.dry_run,
        quiet: cmd.quiet,
        force: cmd.force,
      },

      CliCommands::List(cmd) => Commands::List {
        tree: cmd.tree,
        long: cmd.long,
        source: cmd.source,
        export: cmd.export,
        import: cmd.import,
        less: cmd.less,
        json: cmd.json,
        profile: cmd.profile,
      },

      CliCommands::Apply(cmd) => Commands::Apply {
        check: cmd.check,
        dry_run: cmd.dry_run,
        force: cmd.force,
        verbose: cmd.verbose,
        quiet: cmd.quiet,
        json: cmd.json,
        no_hooks: cmd.no_hooks,
      },

      CliCommands::Repo(cmd) => Commands::Repo {
        mode: cmd.mode.into(),
      },
      CliCommands::Cat(cmd) => Commands::Cat {
        target: cmd.target,
        less: cmd.less,
        profile: cmd.profile,
      },

      CliCommands::Clean(cmd) => Commands::Clean {
        dry_run: cmd.dry_run,
        quiet: cmd.quiet,
      },

      CliCommands::Completions(cmd) => Commands::Completions {
        shell: cmd.shell.to_string(),
      },

      CliCommands::Status(cmd) => Commands::Status {
        json: cmd.json,
        counter: cmd.counter,
        all: cmd.all,
        less: cmd.less,
        profile: cmd.profile,
      },

      CliCommands::Doctor(cmd) => Commands::Doctor {
        fix: cmd.fix,
        json: cmd.json,
      },

      CliCommands::Edit(cmd) => Commands::Edit {
        target: cmd.target,
        profile: cmd.profile,
      },

      CliCommands::Secret(cmd) => Commands::Secret {
        mode: match cmd.mode {
          CliSecretMode::Add { file } => SecretMode::Add { file },
          CliSecretMode::Remove { file } => SecretMode::Remove { file },
          CliSecretMode::List => SecretMode::List,
          CliSecretMode::Status { json, verify } => SecretMode::Status { json, verify },
          CliSecretMode::Encrypt => SecretMode::Encrypt,
          CliSecretMode::Decrypt { force } => SecretMode::Decrypt { force },
        },
      },

      CliCommands::Info(cmd) => Commands::Info {
        mode: cmd.mode.into(),
      },

      CliCommands::Git(cmd) => Commands::Git {
        mode: cmd.mode.into(),
      },

      CliCommands::Sync(cmd) => Commands::Sync {
        dry_run: cmd.dry_run,
        quiet: cmd.quiet,
        force: cmd.force,
        no_hooks: cmd.no_hooks,
      },
      CliCommands::Del(cmd) => Commands::Del {
        target: cmd.target,
        profile: cmd.profile,
        all: cmd.all,
        dry_run: cmd.dry_run,
        quiet: cmd.quiet,
        force: cmd.force,
        purge: cmd.purge,
      },
      CliCommands::Import(cmd) => Commands::Import {
        url: cmd.url,
        dest: cmd.dest,
        force: cmd.force,
        quiet: cmd.quiet,
        dry_run: cmd.dry_run,
      },
      CliCommands::Mv(cmd) => Commands::Mv {
        source: cmd.source,
        dest: cmd.dest,
        dry_run: cmd.dry_run,
        quiet: cmd.quiet,
      },
      CliCommands::Exclude(cmd) => Commands::Exclude {
        mode: match cmd.mode {
          CliExcludeMode::Add { pattern } => ExcludeMode::Add { pattern },
          CliExcludeMode::Remove { pattern } => ExcludeMode::Remove { pattern },
          CliExcludeMode::List => ExcludeMode::List,
        },
      },
      CliCommands::Open(_) => Commands::Open,
      CliCommands::Stats(cmd) => Commands::Stats { json: cmd.json },
      CliCommands::Backup(cmd) => Commands::Backup {
        mode: match cmd.mode {
          None => BackupMode::Create { output: cmd.output },
          Some(CliBackupMode::List) => BackupMode::List,
          Some(CliBackupMode::Restore { file, to, force }) => {
            BackupMode::Restore { file, to, force }
          }
        },
      },
      CliCommands::Suggest(cmd) => Commands::Suggest { add: cmd.add },
      CliCommands::Snapshot(cmd) => Commands::Snapshot { output: cmd.output },
      CliCommands::SourcePath(cmd) => Commands::SourcePath {
        target: cmd.target,
        profile: cmd.profile,
      },
      CliCommands::Group(cmd) => Commands::Group {
        mode: match cmd.mode {
          CliGroupMode::Create { name, files } => GroupMode::Create { name, files },
          CliGroupMode::Add { name, files } => GroupMode::Add { name, files },
          CliGroupMode::Remove { name, files } => GroupMode::Remove { name, files },
          CliGroupMode::Delete { name } => GroupMode::Delete { name },
          CliGroupMode::Rename { from, to } => GroupMode::Rename { from, to },
          CliGroupMode::List => GroupMode::List,
          CliGroupMode::Apply { name } => GroupMode::Apply { name },
          CliGroupMode::Unlink { name } => GroupMode::Unlink { name },
        },
      },
      CliCommands::Profile(cmd) => Commands::Profile {
        mode: match cmd.mode {
          CliProfileMode::Create { name, description } => ProfileMode::Create { name, description },
          CliProfileMode::Add { files, from, to } => ProfileMode::Add { files, from, to },
          CliProfileMode::Mv { files, from, to } => ProfileMode::Mv { files, from, to },
          CliProfileMode::Delete {
            name,
            dry_run,
            force,
          } => ProfileMode::Delete {
            name,
            dry_run,
            force,
          },
          CliProfileMode::Rename {
            from,
            to,
            description,
          } => ProfileMode::Rename {
            from,
            to,
            description,
          },
          CliProfileMode::List {
            long,
            less,
            json,
            name,
          } => ProfileMode::List {
            long,
            less,
            json,
            name,
          },
          CliProfileMode::Set { name, auto: _ } => ProfileMode::Set { name },
          CliProfileMode::Match {
            name,
            host,
            os,
            env,
            clear,
          } => ProfileMode::Match {
            name,
            host,
            os,
            env,
            clear,
          },
          CliProfileMode::Unset => ProfileMode::Unset,
          CliProfileMode::Current => ProfileMode::Current,
          CliProfileMode::Migrate { dry_run } => ProfileMode::Migrate { dry_run },
        },
      },
      CliCommands::Diff(cmd) => Commands::Diff {
        target: cmd.target,
        profiles: cmd.profiles,
        less: cmd.less,
      },
      CliCommands::Adopt(cmd) => Commands::Adopt {
        targets: cmd.targets,
        all: cmd.all,
        dry_run: cmd.dry_run,
        force: cmd.force,
      },
      CliCommands::Prune(cmd) => Commands::Prune {
        dry_run: cmd.dry_run,
        deep: cmd.deep,
      },
      CliCommands::Undo(cmd) => Commands::Undo {
        dry_run: cmd.dry_run,
        force: cmd.force,
      },
      CliCommands::Log(cmd) => Commands::Log {
        target: cmd.target,
        limit: cmd.limit,
        patch: cmd.patch,
        less: cmd.less,
      },
      CliCommands::Why(cmd) => Commands::Why {
        target: cmd.target,
        json: cmd.json,
      },
      CliCommands::Config(cmd) => Commands::Config {
        mode: match cmd.mode {
          CliConfigMode::Get { key } => ConfigMode::Get { key },
          CliConfigMode::Set { key, value } => ConfigMode::Set { key, value },
          CliConfigMode::Path => ConfigMode::Path,
        },
      },
      CliCommands::Hook(cmd) => Commands::Hook {
        mode: match cmd.mode {
          CliHookMode::Add { event, command } => HookMode::Add {
            event: match event {
              CliHookEvent::Apply => HookEvent::Apply,
              CliHookEvent::Sync => HookEvent::Sync,
            },
            command,
          },
          CliHookMode::Remove { number } => HookMode::Remove { number },
          CliHookMode::List => HookMode::List,
          CliHookMode::Approve { force } => HookMode::Approve { force },
        },
      },
    }
  }
}

impl From<CliInfoMode> for InfoMode {
  fn from(value: CliInfoMode) -> Self {
    match value {
      CliInfoMode::License => InfoMode::License,
      CliInfoMode::Credits => InfoMode::Credits,
    }
  }
}

impl From<CliGitMode> for GitMode {
  fn from(value: CliGitMode) -> Self {
    match value {
      CliGitMode::Status { args } if args.is_empty() => GitMode::Status,
      CliGitMode::Status { args } => {
        GitMode::Run(std::iter::once("status".to_string()).chain(args).collect())
      }
      CliGitMode::Run(args) => GitMode::Run(args),
    }
  }
}

impl From<CliRepoMode> for RepoMode {
  fn from(value: CliRepoMode) -> Self {
    match value {
      CliRepoMode::Path => RepoMode::Path,
    }
  }
}
