use crate::parser::Cli;
use anyhow::{Result, anyhow};
use clap::CommandFactory;
use clap_complete::{Shell, generate};
use std::io::{self, Write};
use std::str::FromStr;

pub fn generate_completions(shell: &str) -> Result<()> {
  let shell = Shell::from_str(shell).map_err(|_| anyhow!("Unsupported shell: {}", shell))?;
  io::stdout().write_all(script(shell).as_bytes())?;
  Ok(())
}

/// The script made by clap, which knows commands and options, extended with the
/// names of managed files, profiles and groups.
pub(crate) fn script(shell: Shell) -> String {
  let mut generated = Vec::new();
  generate(shell, &mut Cli::command(), "tildr", &mut generated);
  let generated = String::from_utf8_lossy(&generated).into_owned();

  match shell {
    Shell::Bash => generated + include_str!("completions/names.bash"),
    Shell::Fish => generated + include_str!("completions/names.fish"),
    // An autoloaded file has to define `_tildr`, so the generated one is renamed.
    Shell::Zsh => generated.replacen(
      "\n_tildr() {\n",
      concat!(
        "\n",
        include_str!("completions/names.zsh"),
        "\n_tildr_options() {\n"
      ),
      1,
    ),
    _ => generated,
  }
}
