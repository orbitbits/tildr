use clap::{Args, Subcommand};

#[derive(Args, Debug, Clone)]
#[command(
  about = "Manage encryption/decryption of sensitive dotfiles",
  after_help = "\
EXAMPLES:
  tildr secret add ~/.ssh/id_rsa
  tildr secret list
  tildr secret status
  tildr secret encrypt
  tildr secret decrypt\n"
)]
pub struct Command {
  #[command(subcommand)]
  pub mode: CliSecretMode,
}

#[derive(Subcommand, Debug, Clone)]
pub enum CliSecretMode {
  /// Register a file as sensitive and encrypt it
  Add {
    /// Path to the sensitive file (absolute or ~/relative)
    file: String,
  },

  /// Unregister a file (does not delete the original)
  #[command(name = "rm")]
  Remove {
    /// HOME path or relative path as listed in .tildr/encrypted-items
    file: String,
  },

  /// List all registered sensitive files
  List,

  /// Show which registered files changed, are missing or are not encrypted yet
  Status {
    /// Print the result as JSON
    #[arg(long)]
    json: bool,
    /// Decrypt the bundle and compare contents instead of dates
    #[arg(long)]
    verify: bool,
  },

  /// Re-encrypt all registered files into the bundle
  Encrypt,

  /// Decrypt the bundle and restore files to HOME
  Decrypt {
    /// Replace local files that differ without asking
    #[arg(short, long)]
    force: bool,
  },
}
