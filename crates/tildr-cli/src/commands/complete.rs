use clap::{Parser, ValueEnum};
use tildr_domain::{Commands, CompletionKind};

/// Internal command that the completion scripts call to list names.
///
/// It is parsed apart from [`crate::Cli`], so help and completions do not show it.
#[derive(Parser, Debug)]
#[command(name = NAME)]
pub struct Command {
  kind: CliCompletionKind,
  #[arg(default_value = "", allow_hyphen_values = true)]
  word: String,
}

pub const NAME: &str = "__complete";

#[derive(ValueEnum, Debug, Clone, Copy)]
enum CliCompletionKind {
  Files,
  Profiles,
  Groups,
}

impl From<Command> for Commands {
  fn from(value: Command) -> Self {
    Commands::Complete {
      kind: match value.kind {
        CliCompletionKind::Files => CompletionKind::Files,
        CliCompletionKind::Profiles => CompletionKind::Profiles,
        CliCompletionKind::Groups => CompletionKind::Groups,
      },
      word: value.word,
    }
  }
}
