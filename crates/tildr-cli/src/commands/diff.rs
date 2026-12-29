use clap::Args;

#[derive(Args, Debug, Clone)]
#[command(
  about = "Show how HOME differs from the repository, or one profile from another",
  after_help = "\
EXAMPLES:
  tildr diff
  tildr diff .bashrc
  tildr diff .bashrc --profile work
  tildr diff --profile laptop --profile work\n"
)]
pub struct Command {
  /// File or directory to compare (defaults to every managed file)
  pub target: Option<String>,
  /// Variant to compare with HOME; give it twice to compare two profiles
  #[arg(short, long = "profile", value_name = "NAME")]
  pub profiles: Vec<String>,
  /// View the output in an interactive pager
  #[arg(long)]
  pub less: bool,
}
