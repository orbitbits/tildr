//! State that belongs to one machine, and helpers without filesystem commands.

use std::{fs, path::Path, path::PathBuf};
use tildr_core::{config::Config, context::Context};
use tildr_domain::ProfileMode;

use crate::{
  edit::preferred_editor,
  profile::{self, Profiles},
  utils::{secrets::ignore_secret_sources, tildrignore},
};

fn test_context(name: &str) -> (PathBuf, Context) {
  let root = std::env::temp_dir().join(format!("tildr-test-state-{name}-{}", std::process::id()));
  let _ = fs::remove_dir_all(&root);
  let home = root.join("home");
  let repo = home.join(".dotfiles");
  fs::create_dir_all(repo.join(".tildr")).unwrap();

  let mut config = Config::default();
  config.git.auto_commit = false;
  (
    root,
    Context {
      config,
      repo_path: repo,
      home_path: home,
    },
  )
}

#[test]
fn choosing_a_profile_does_not_change_the_shared_file() {
  let (root, ctx) = test_context("active");
  let shared = ctx.repo_path.join(".tildr/profiles.json");
  fs::write(
    &shared,
    r#"{"active":"work","profiles":{"work":{},"home":{}}}"#,
  )
  .unwrap();

  // Repositories from older versions keep working until a choice is made here.
  assert_eq!(
    Profiles::load(&ctx).unwrap().active.as_deref(),
    Some("work")
  );

  let set = ProfileMode::Set {
    name: Some("home".to_string()),
  };
  profile::run(&ctx, &set).unwrap();
  let stored: serde_json::Value =
    serde_json::from_str(&fs::read_to_string(&shared).unwrap()).unwrap();
  assert_eq!(stored["active"], "work");
  assert_eq!(
    Profiles::load(&ctx).unwrap().active.as_deref(),
    Some("home")
  );

  // No profile is a choice too, and does not fall back to the shared value.
  profile::run(&ctx, &ProfileMode::Unset).unwrap();
  assert_eq!(Profiles::load(&ctx).unwrap().active, None);

  let ignored = fs::read_to_string(ctx.repo_path.join(".tildr/.gitignore")).unwrap();
  assert!(ignored.lines().any(|line| line == "local.json"));
  fs::remove_dir_all(&root).ok();
}

#[test]
fn profile_delete_asks_before_losing_a_different_variant() {
  let (root, ctx) = test_context("delete");
  for (path, content) in [("common/.a", "common"), ("profiles/work/.a", "work")] {
    let path = ctx.repo_path.join(path);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, content).unwrap();
  }
  fs::write(
    ctx.repo_path.join(".tildr/profiles.json"),
    r#"{"profiles":{"work":{}}}"#,
  )
  .unwrap();

  let delete = ProfileMode::Delete {
    name: "work".to_string(),
    dry_run: true,
    force: false,
  };
  profile::run(&ctx, &delete).unwrap();

  assert!(ctx.repo_path.join("profiles/work/.a").exists());
  assert!(Profiles::load(&ctx).unwrap().profiles.contains_key("work"));
  fs::remove_dir_all(&root).ok();
}

#[test]
fn every_stored_copy_of_a_secret_is_ignored_by_git() {
  let (root, ctx) = test_context("secret-copies");
  fs::write(ctx.repo_path.join(".tildr/encrypted-items"), ".token\n").unwrap();
  fs::write(ctx.repo_path.join(".gitignore"), "common/.token\n").unwrap();
  for path in ["common/.token", "profiles/work/.token"] {
    let path = ctx.repo_path.join(path);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, "secret").unwrap();
  }

  ignore_secret_sources(&ctx.repo_path).unwrap();
  ignore_secret_sources(&ctx.repo_path).unwrap();

  assert_eq!(
    fs::read_to_string(ctx.repo_path.join(".gitignore")).unwrap(),
    "common/.token\nprofiles/work/.token\n"
  );
  fs::remove_dir_all(&root).ok();
}

#[test]
fn nolink_pattern_escapes_glob_characters() {
  let (root, ctx) = test_context("escape");
  tildrignore::append_path(&ctx.repo_path, Path::new("a[1]*.txt")).unwrap();

  assert_eq!(
    tildrignore::list(&ctx.repo_path).unwrap(),
    vec![r"/a\[1\]\*.txt"]
  );
  assert!(tildrignore::remove(&ctx.repo_path, "missing").is_err());
  fs::remove_dir_all(&root).ok();
}

#[test]
fn visual_wins_over_editor_and_empty_values_are_skipped() {
  let both = |name: &str| Some(name.to_lowercase());
  assert_eq!(preferred_editor(both), "visual");

  let empty_visual = |name: &str| {
    (name == "EDITOR")
      .then(|| "vi".to_string())
      .or(Some(String::new()))
  };
  assert_eq!(preferred_editor(empty_visual), "vi");
  assert_eq!(preferred_editor(|_| None), "nano");
}

#[cfg(unix)]
#[test]
fn editor_arguments_and_path_reach_the_program() {
  let output = crate::edit::editor_command("printf '%s|' --wait", Path::new("/tmp/a b"))
    .output()
    .unwrap();
  assert_eq!(String::from_utf8_lossy(&output.stdout), "--wait|/tmp/a b|");
}
