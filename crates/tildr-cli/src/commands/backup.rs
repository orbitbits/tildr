use clap::{Args, Subcommand};

#[derive(Args, Debug, Clone)]
#[command(
  about = "Create, list and restore backup tarballs of the repository",
  args_conflicts_with_subcommands = true,
  after_help = "\
EXAMPLES:
  tildr backup
  tildr backup --output ~/my-backup.tar.gz
  tildr backup list
  tildr backup restore
  tildr backup restore ~/my-backup.tar.gz --to ~/inspect\n"
)]
pub struct Command {
  /// Custom output path for the backup file
  #[arg(long, value_name = "FILE")]
  pub output: Option<String>,

  #[command(subcommand)]
  pub mode: Option<CliBackupMode>,
}

#[derive(Subcommand, Debug, Clone)]
pub enum CliBackupMode {
  /// List the backups in HOME, newest first
  List,

  /// Replace the repository with a backup and relink HOME
  Restore {
    /// Backup file (defaults to the newest one in HOME)
    file: Option<String>,
    /// Extract to this new directory instead of replacing the repository
    #[arg(long, value_name = "DIR")]
    to: Option<String>,
    /// Replace the repository without asking
    #[arg(short, long)]
    force: bool,
  },
}
