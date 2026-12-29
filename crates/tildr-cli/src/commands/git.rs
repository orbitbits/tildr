use clap::{Args, Subcommand};

#[derive(Subcommand, Debug, Clone)]
#[command(
  about = "Run Git commands scoped to the Tildr repository",
  after_help = "\
EXAMPLES:
  tildr git status
  tildr git log --oneline
  tildr git -- remote -v\n"
)]
pub enum CliGitMode {
  /// Show the working tree status
  Status {
    /// Options passed to `git status`, for example --short
    #[arg(trailing_var_arg = true, allow_hyphen_values = true)]
    args: Vec<String>,
  },
  /// Any other Git command, with its arguments
  #[command(external_subcommand)]
  Run(Vec<String>),
}

#[derive(Args, Debug, Clone)]
pub struct Command {
  #[command(subcommand)]
  pub mode: CliGitMode,
}
