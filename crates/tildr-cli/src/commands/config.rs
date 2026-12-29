use clap::{Args, Subcommand};

#[derive(Args, Debug, Clone)]
#[command(
  about = "Read and change the settings of config.toml",
  after_help = "\
EXAMPLES:
  tildr config get
  tildr config get git.auto_commit
  tildr config set git.auto_commit false
  tildr config path\n"
)]
pub struct Command {
  #[command(subcommand)]
  pub mode: CliConfigMode,
}

#[derive(Subcommand, Debug, Clone)]
pub enum CliConfigMode {
  /// Show one setting, or all of them
  Get {
    /// Setting, such as git.auto_commit
    key: Option<String>,
  },
  /// Change a setting
  Set {
    /// Setting, such as git.auto_commit
    key: String,
    /// New value (an empty value clears an optional setting)
    value: String,
  },
  /// Print the path of config.toml
  Path,
}
