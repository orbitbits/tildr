use clap::Args;

#[derive(Args, Debug, Clone)]
#[command(
  about = "Undo the last committed Tildr operation and relink HOME",
  after_help = "\
EXAMPLES:
  tildr undo --dry-run
  tildr undo\n"
)]
pub struct Command {
  /// Show what would be done without making changes
  #[arg(short = 'n', short_alias = 'd', long)]
  pub dry_run: bool,
  /// Undo without asking
  #[arg(short, long)]
  pub force: bool,
}
