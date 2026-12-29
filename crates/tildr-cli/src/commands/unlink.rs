use clap::Args;

#[derive(Args, Debug, Clone)]
#[command(
  about = "Remove symlinks from your HOME without touching repository files",
  after_help = "\
EXAMPLES:
  tildr unlink
  tildr unlink .config/nvim/
  tildr unlink .config/nvim/init.vim .config/nvim/lua/plugins.lua
  tildr unlink .config/nvim/init.vim
  tildr unlink .bashrc --profile archlinux\n"
)]
pub struct Command {
  /// File(s) or directory(s) to unlink (auto-detected). If not provided, an interactive picker will be shown
  pub targets: Vec<String>,

  /// Resolve targets in a specific profile, or no-profile for shared files
  #[arg(short, long)]
  pub profile: Option<String>,

  /// Unlink every file effective for the active profile from HOME
  #[arg(short, long, conflicts_with = "targets")]
  pub all: bool,

  /// Show what would be done without making changes
  #[arg(short = 'n', short_alias = 'd', long)]
  pub dry_run: bool,

  /// Suppress output
  #[arg(short, long)]
  pub quiet: bool,

  /// Skip confirmation prompts without asking
  #[arg(short, long)]
  pub force: bool,
}
