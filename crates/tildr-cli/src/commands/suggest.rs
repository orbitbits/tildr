use clap::Args;

#[derive(Args, Debug, Clone)]
#[command(
  about = "Suggest files in $HOME that could be managed by Tildr",
  after_help = "\
EXAMPLES:
  tildr suggest
  tildr suggest --add\n"
)]
pub struct Command {
  /// Choose suggestions from a list and add them
  #[arg(long)]
  pub add: bool,
}
