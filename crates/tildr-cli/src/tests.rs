use crate::Cli;
use clap::{CommandFactory, Parser};

#[test]
fn dry_run_accepts_the_documented_flag_and_the_old_one() {
  let commands: &[&[&str]] = &[
    &["add", ".a"],
    &["apply"],
    &["clean"],
    &["del", ".a"],
    &["import", "url"],
    &["mv", ".a", ".b"],
    &["restore", ".a"],
    &["unlink", ".a"],
    &["sync"],
    &["adopt", ".a"],
    &["prune"],
    &["undo"],
    &["profile", "del", "work"],
    &["profile", "migrate"],
  ];

  Cli::command().debug_assert();
  for command in commands {
    for flag in ["-n", "-d", "--dry-run"] {
      let args = ["tildr"].iter().chain(*command).chain([&flag]);
      assert!(Cli::try_parse_from(args).is_ok(), "{command:?} {flag}");
    }
  }
}

#[test]
fn completion_scripts_add_the_names_of_the_repository() {
  use crate::completions::script;
  use clap_complete::Shell;

  for shell in [Shell::Bash, Shell::Zsh, Shell::Fish] {
    let script = script(shell);
    assert!(script.contains("tildr __complete"), "{shell}");
  }

  // Autoload calls `_tildr`, which falls back to the generated function.
  let zsh = script(Shell::Zsh);
  assert_eq!(zsh.matches("\n_tildr() {\n").count(), 1);
  assert_eq!(zsh.matches("\n_tildr_options() {\n").count(), 1);
}

#[test]
fn git_accepts_any_command_with_or_without_the_separator() {
  use tildr_domain::{Commands, GitMode};

  for arguments in [
    &["tildr", "git", "log", "--oneline"][..],
    &["tildr", "git", "--", "log", "--oneline"][..],
  ] {
    let command: Commands = Cli::try_parse_from(arguments).unwrap().command.into();
    let expected = GitMode::Run(vec!["log".to_string(), "--oneline".to_string()]);
    assert_eq!(command, Commands::Git { mode: expected });
  }
}
