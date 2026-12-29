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
