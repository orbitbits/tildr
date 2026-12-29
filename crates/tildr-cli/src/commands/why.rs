use clap::Args;

#[derive(Args, Debug, Clone)]
#[command(
  about = "Explain which version of a file is active and why",
  after_help = "\
EXAMPLES:
  tildr why .bashrc
  tildr why ~/.config/nvim/init.lua --json\n"
)]
pub struct Command {
  /// File, as its HOME path
  pub target: String,
  /// Print the result as JSON
  #[arg(long)]
  pub json: bool,
}
