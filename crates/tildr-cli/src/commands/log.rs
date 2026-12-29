use clap::Args;

#[derive(Args, Debug, Clone)]
#[command(
  about = "Show the history of the repository or of one file",
  after_help = "\
EXAMPLES:
  tildr log
  tildr log .bashrc
  tildr log .bashrc --patch
  tildr log .config/nvim -n 5\n"
)]
pub struct Command {
  /// File or directory, as its HOME path
  pub target: Option<String>,
  /// Show at most this many commits
  #[arg(short = 'n', long, value_name = "COUNT")]
  pub limit: Option<usize>,
  /// Show the changes of each commit
  #[arg(short, long)]
  pub patch: bool,
  /// View the output in an interactive pager
  #[arg(long)]
  pub less: bool,
}
