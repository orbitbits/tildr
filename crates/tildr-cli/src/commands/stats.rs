use clap::Args;

#[derive(Args, Debug, Clone)]
#[command(
  about = "Show statistics about managed files",
  after_help = "\
EXAMPLES:
  tildr stats
  tildr stats --json\n"
)]
pub struct Command {
  /// Print the result as JSON
  #[arg(long)]
  pub json: bool,
}
