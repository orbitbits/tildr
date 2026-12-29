use clap::Args;

#[derive(Args, Debug, Clone)]
#[command(
  about = "Check the health of the Tildr environment and detect issues",
  after_help = "\
EXAMPLES:
  tildr doctor
  tildr doctor --fix
  tildr doctor --json\n"
)]
pub struct Command {
  /// Repair missing, outdated and orphaned links before checking
  #[arg(long)]
  pub fix: bool,
  /// Print the result as JSON
  #[arg(long)]
  pub json: bool,
}
