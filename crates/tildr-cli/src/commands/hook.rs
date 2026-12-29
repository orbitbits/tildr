use clap::{Args, Subcommand, ValueEnum};

#[derive(Args, Debug, Clone)]
#[command(
  about = "Run commands after links or synchronized files change",
  long_about = "\
Run commands after links or synchronized files change.

Hooks are stored in the repository and run with `sh -c` in HOME. A hook that
came from another machine or from a cloned repository does not run until you
approve it on this machine with `tildr hook approve`.",
  after_help = "\
EXAMPLES:
  tildr hook add apply 'tmux source-file ~/.tmux.conf'
  tildr hook list
  tildr hook approve
  tildr hook rm 1\n"
)]
pub struct Command {
  #[command(subcommand)]
  pub mode: CliHookMode,
}

#[derive(ValueEnum, Debug, Clone, Copy)]
pub enum CliHookEvent {
  /// After links were created, changed or removed
  Apply,
  /// After `tildr sync` pulled changes
  Sync,
}

#[derive(Subcommand, Debug, Clone)]
pub enum CliHookMode {
  /// Add a hook and approve it on this machine
  Add {
    /// When to run the command
    event: CliHookEvent,
    /// Shell command
    command: String,
  },
  /// Remove a hook by its number in the list
  #[command(name = "rm")]
  Remove {
    /// Number shown by `tildr hook list`
    number: usize,
  },
  /// List the hooks and whether they are approved on this machine
  List,
  /// Review the hooks of the repository and allow them on this machine
  Approve {
    /// Approve without asking
    #[arg(short, long)]
    force: bool,
  },
}
