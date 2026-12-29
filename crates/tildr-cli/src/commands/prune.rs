use clap::Args;

#[derive(Args, Debug, Clone)]
#[command(
  about = "Remove links in HOME whose file left the repository",
  after_help = "\
EXAMPLES:
  tildr prune --dry-run
  tildr prune
  tildr prune --deep\n"
)]
pub struct Command {
  /// Show what would be done without making changes
  #[arg(short = 'n', short_alias = 'd', long)]
  pub dry_run: bool,
  /// Search the whole HOME, not only the places used by managed files
  #[arg(long)]
  pub deep: bool,
}
