use clap::Args;

#[derive(Args, Debug, Clone)]
#[command(
  about = "Push and pull repository changes with the remote",
  after_help = "\
EXAMPLE:
  tildr sync
  tildr sync --quiet\n"
)]
pub struct Command {
  /// Show what would be done without making changes
  #[arg(short = 'n', short_alias = 'd', long)]
  pub dry_run: bool,

  /// Suppress output
  #[arg(short, long)]
  pub quiet: bool,

  /// Use a force-with-lease push when pushing changes
  #[arg(short, long)]
  pub force: bool,

  /// Do not run the hooks of the repository
  #[arg(long)]
  pub no_hooks: bool,
}
