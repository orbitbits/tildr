use clap::Args;

#[derive(Args, Debug, Clone)]
#[command(
  about = "Take the HOME version of a file into the repository and link it again",
  after_help = "\
EXAMPLES:
  tildr adopt .bashrc
  tildr adopt .config/nvim
  tildr adopt --all --dry-run\n"
)]
pub struct Command {
  /// Files or directories whose HOME version should win
  #[arg(required_unless_present = "all")]
  pub targets: Vec<String>,
  /// Adopt every managed file that is not a symlink in HOME
  #[arg(long, conflicts_with = "targets")]
  pub all: bool,
  /// Show what would be done without making changes
  #[arg(short = 'n', short_alias = 'd', long)]
  pub dry_run: bool,
  /// Replace the repository versions without asking
  #[arg(short, long)]
  pub force: bool,
}
