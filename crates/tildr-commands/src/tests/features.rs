//! Rules of the 0.4.0 features that do not need files.

use std::{collections::HashMap, path::Path};

use crate::{
  hook::printable,
  log::pathspecs,
  profile::ProfileDef,
  profile_match::{Machine, MatchRule, distribution, matching_profiles, wildcard_match},
  undo::last_operation,
  utils::secret_scan::{by_content, by_name},
};

fn machine() -> Machine {
  Machine {
    host: "NB-ana".to_string(),
    systems: vec!["linux".to_string(), "arch".to_string()],
    env: |name| (name == "COMPANY").then(|| "acme".to_string()),
  }
}

fn rule(host: Option<&str>, os: Option<&str>, env: Option<&str>) -> MatchRule {
  let own = |value: Option<&str>| value.map(str::to_string);
  MatchRule::new(own(host), own(os), own(env)).unwrap()
}

#[test]
fn wildcards_match_whole_names() {
  for (pattern, text, expected) in [
    ("nb-*", "nb-ana", true),
    ("NB-*", "nb-ana", true),
    ("nb-*", "my-nb-ana", false),
    ("*-ana", "nb-ana", true),
    ("nb-???", "nb-ana", true),
    ("nb-??", "nb-ana", false),
    ("*a*a", "nb-ana", true),
    ("", "", true),
    ("*", "", true),
    ("nb", "nb-ana", false),
  ] {
    assert_eq!(wildcard_match(pattern, text), expected, "{pattern} {text}");
  }
}

#[test]
fn a_rule_needs_all_its_conditions() {
  let machine = machine();
  assert!(rule(Some("nb-*"), Some("arch"), None).matches(&machine));
  assert!(!rule(Some("nb-*"), Some("macos"), None).matches(&machine));
  assert!(rule(None, None, Some("COMPANY")).matches(&machine));
  assert!(rule(None, None, Some("COMPANY=acme")).matches(&machine));
  assert!(!rule(None, None, Some("COMPANY=other")).matches(&machine));

  assert!(!MatchRule::default().matches(&machine));
  assert!(MatchRule::new(None, None, None).is_err());
  assert!(MatchRule::new(Some(" ".to_string()), None, None).is_err());
}

#[test]
fn the_most_specific_rule_wins() {
  let def = |rules: Vec<MatchRule>| ProfileDef {
    rules,
    ..Default::default()
  };
  let profiles = HashMap::from([
    ("a".to_string(), def(vec![rule(None, Some("linux"), None)])),
    (
      "b".to_string(),
      def(vec![rule(Some("nb-*"), Some("linux"), None)]),
    ),
    ("c".to_string(), def(vec![rule(Some("other"), None, None)])),
  ]);

  let names: Vec<String> = matching_profiles(&profiles, &machine())
    .into_iter()
    .map(|(name, _)| name)
    .collect();
  assert_eq!(names, ["b", "a"]);
}

#[test]
fn the_distribution_comes_from_os_release() {
  assert_eq!(
    distribution("NAME=\"X\"\nID_LIKE=debian\nID=\"ubuntu\"\n").as_deref(),
    Some("ubuntu")
  );
  assert_eq!(distribution(""), None);
}

#[test]
fn undo_skips_what_was_already_undone() {
  let commit = |hash: &str, parents: &str, subject: &str, body: &str| {
    format!("{hash}\x1f{parents}\x1f{subject}\x1f{body}\x1e\n")
  };
  let revert = |hash: &str, target: &str| {
    commit(
      hash,
      "p",
      "Revert",
      &format!("This reverts commit {target}.\n"),
    )
  };
  let base = commit("b", "a", "tildr: add b", "") + &commit("a", "r", "tildr: add a", "");
  let last = |history: &str| last_operation(history).map(|commit| commit.hash.to_string());

  assert_eq!(last(&base).unwrap(), "b");
  assert_eq!(last(&(revert("c", "b") + &base)).unwrap(), "a");
  // The user reverted the undo, so the operation is there again.
  assert_eq!(
    last(&(revert("d", "c") + &revert("c", "b") + &base)).unwrap(),
    "b"
  );

  assert!(last(&commit("m", "x y", "tildr: merge", "")).is_err());
  assert!(last(&commit("r", "", "tildr: add first", "")).is_err());
  assert!(last(&(commit("u", "b", "my change", "") + &base)).is_err());
  assert!(last("").is_err());
}

#[test]
fn log_paths_cover_every_storage_location() {
  let specs = pathspecs(Path::new(".a[1]"));
  assert!(specs.contains(&":(top,literal)common/.a[1]".to_string()));
  assert!(specs.contains(&r":(top,glob)profiles/*/.a\[1\]".to_string()));
}

#[test]
fn secrets_are_recognized_by_name() {
  for name in [
    ".env",
    ".env.local",
    ".ssh/id_ed25519",
    ".netrc",
    ".aws/credentials",
  ] {
    assert!(by_name(Path::new(name)).is_some(), "{name}");
  }
  for name in [
    ".env.example",
    ".ssh/id_ed25519.pub",
    ".ssh/config",
    ".bashrc",
    "credentials",
  ] {
    assert!(by_name(Path::new(name)).is_none(), "{name}");
  }
}

#[test]
fn secrets_are_recognized_by_content() {
  let begin = |kind: &str| format!("-----BEGIN {kind}-----\nabc\n");
  let token = "x9".repeat(20);

  assert!(by_content(&begin("OPENSSH PRIVATE KEY")).is_some());
  assert!(by_content(&begin("PGP PRIVATE KEY BLOCK")).is_some());
  assert!(by_content(&begin("CERTIFICATE")).is_none());
  assert!(by_content(&format!("token: \"ghp_{token}\"")).is_some());
  assert!(by_content("export TOKEN=ghp_short").is_none());
  assert!(by_content(&format!("my_npm_{token}")).is_none());
  assert!(by_content("grep 'BEGIN PRIVATE KEY' file").is_none());
}

#[test]
fn hidden_characters_of_a_hook_are_shown() {
  assert_eq!(printable("echo olá"), "echo olá");
  assert_eq!(
    printable("a\x1b[2Kb\r\u{202e}"),
    r"a\u{1b}[2Kb\u{d}\u{202e}"
  );
}
