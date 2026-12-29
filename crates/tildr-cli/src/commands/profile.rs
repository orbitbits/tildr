use clap::{Args, Subcommand};

#[derive(Args, Debug, Clone)]
#[command(
  about = "Manage profile variants and switch dotfiles between machines",
  long_about = "\
Manage profile variants for machine-specific dotfiles.

Files in common/ are shared by every machine and are addressed as no-profile
in profile commands. A named profile such as linux, work, or laptop can
override any no-profile file. When you run
`tildr profile set <name>`, Tildr saves the active profile and immediately
relinks HOME so matching files point at profiles/<name>/ while the rest keep
using common/.",
  after_help = "\
EXAMPLES:
  # First-time migration: move old repo-root dotfiles into common/
  tildr profile migrate --dry-run
  tildr profile migrate

  # Create a machine profile and move selected no-profile files into it
  tildr profile create work --description 'Work environment'
  tildr profile mv no-profile -f .bashrc .ssh/config --to work
  tildr profile mv no-profile -f ~/.xinitrc --to work

  # Switch profile and relink HOME immediately
  tildr profile set work
  tildr status

  # Copy or move variants between profiles
  tildr profile add work -f .bashrc --to laptop
  tildr profile mv work --to no-profile
  tildr profile rename
  tildr profile rename linux archlinux --description 'Dotfiles Arch Linux'

  tildr profile del work
  tildr profile list
  tildr profile list --long
  tildr profile list work --long
  tildr profile list --less
  tildr profile set work
  tildr profile match laptop --host 'nb-*'
  tildr profile set --auto
  tildr profile current
  tildr profile unset\n"
)]
pub struct Command {
  #[command(subcommand)]
  pub mode: CliProfileMode,
}

#[derive(Subcommand, Debug, Clone)]
pub enum CliProfileMode {
  /// Create a new profile
  Create {
    /// Profile name
    name: String,
    /// Optional description
    #[arg(long)]
    description: Option<String>,
  },
  /// Copy files between no-profile files and profiles
  Add {
    /// Files to copy (omit to copy all)
    #[arg(short, long, num_args = 1..)]
    files: Vec<String>,
    /// Source ("no-profile" or profile name)
    from: String,
    /// Destination ("no-profile" or profile name)
    #[arg(short, long)]
    to: String,
  },
  /// Move files between no-profile files and profiles
  Mv {
    /// Files to move (omit to move all)
    #[arg(short, long, num_args = 1..)]
    files: Vec<String>,
    /// Source ("no-profile" or profile name)
    from: String,
    /// Destination ("no-profile" or profile name)
    #[arg(short, long)]
    to: String,
  },
  /// Delete a profile entirely (restores orphaned files to no-profile storage)
  #[command(name = "del")]
  Delete {
    /// Profile name
    name: String,
    /// Show what would be done without making changes
    #[arg(short = 'n', short_alias = 'd', long)]
    dry_run: bool,
    /// Delete variants that differ from the no-profile files without asking
    #[arg(short, long)]
    force: bool,
  },
  /// Rename a profile
  Rename {
    /// Current profile name
    from: Option<String>,
    /// New profile name
    to: Option<String>,
    /// Replace the profile description
    #[arg(long)]
    description: Option<String>,
  },
  /// List all available profiles
  List {
    /// Show files in each profile
    #[arg(short, long)]
    long: bool,
    /// Page output through less
    #[arg(long)]
    less: bool,
    /// Print the result as JSON
    #[arg(long, conflicts_with_all = ["long", "less"])]
    json: bool,
    /// Profile name to show
    name: Option<String>,
  },
  /// Set the active profile and relink HOME
  Set {
    /// Profile name
    #[arg(required_unless_present = "auto")]
    name: Option<String>,
    /// Follow the match rules again instead of a fixed choice
    #[arg(long, conflicts_with = "name")]
    auto: bool,
  },
  /// Choose the profile of a machine by host name, system or variable
  #[command(
    long_about = "\
Choose the profile of a machine by host name, system or environment variable.

The rules are stored in the repository, so a new machine gets the right profile
on its first `tildr import`. The conditions of one rule must all hold; run the
command again to add an alternative rule. A profile chosen with
`tildr profile set` or removed with `tildr profile unset` on a machine wins over
the rules; `tildr profile set --auto` follows them again.

Without a name, the rules are listed with the result for this machine.",
    after_help = "\
EXAMPLES:
  tildr profile match laptop --host 'nb-*'
  tildr profile match mac --os macos
  tildr profile match arch --os arch --host desktop
  tildr profile match work --env COMPANY=acme
  tildr profile match
  tildr profile match laptop --clear\n"
  )]
  Match {
    /// Profile name (omit to list the rules)
    name: Option<String>,
    /// Host name, with * and ? as wildcards
    #[arg(long, value_name = "PATTERN", requires = "name")]
    host: Option<String>,
    /// System (linux, macos) or distribution ID (arch, debian, fedora)
    #[arg(long, value_name = "NAME", requires = "name")]
    os: Option<String>,
    /// Environment variable, optionally with its value
    #[arg(long, value_name = "NAME[=VALUE]", requires = "name")]
    env: Option<String>,
    /// Remove every rule of the profile
    #[arg(long, requires = "name", conflicts_with_all = ["host", "os", "env"])]
    clear: bool,
  },
  /// Unset the active profile and relink HOME to no-profile files
  Unset,
  /// Show the currently active profile
  Current,
  /// Move old repo-root dotfiles into common/
  #[command(
    long_about = "\
Move old dotfiles stored directly at the repository root into common/.

Use this when upgrading an older Tildr repository to the profile layout. The
command preserves relative paths, so `.bashrc` becomes `common/.bashrc` and
`.config/nvim/init.lua` becomes `common/.config/nvim/init.lua`.

Legacy files under `profiles/common/` are also moved into `common/` when the
target path does not already exist.

Tildr internals and repository control files are left in place: `.tildr/`,
`.git/`, `.gitignore`, `.tildrignore`, `.github/`, and `profiles/` are not moved.
Run with --dry-run first to preview every move.",
    after_help = "\
EXAMPLES:
  tildr profile migrate --dry-run
  tildr profile migrate
  tildr profile list --long
  tildr status\n"
  )]
  Migrate {
    /// Show what would be done without making changes
    #[arg(short = 'n', short_alias = 'd', long)]
    dry_run: bool,
  },
}
