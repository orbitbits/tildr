//! Regressions that lost user data or acted on files Tildr does not own.
#![cfg(unix)]

use std::{
  fs,
  os::unix::fs::symlink,
  path::{Path, PathBuf},
  sync::atomic::{AtomicU64, Ordering},
};
use tildr_core::{config::Config, context::Context};
use tildr_domain::GroupMode;
use tildr_fs::symlink::is_symlink_to;

use crate::{
  add::{self, AddArgs},
  apply::{self, ApplyArgs},
  del::{self, DelArgs},
  group,
  mv::{self, MvArgs},
  profile::{ProfileDef, Profiles},
  restore::{self, RestoreArgs},
  status::{self, StatusArgs},
  unlink::{self, UnlinkArgs},
};

struct Fixture {
  root: PathBuf,
  ctx: Context,
}

impl Fixture {
  fn new() -> Self {
    static NEXT_ID: AtomicU64 = AtomicU64::new(0);

    let root = std::env::temp_dir().join(format!(
      "tildr-test-safety-{}-{}",
      std::process::id(),
      NEXT_ID.fetch_add(1, Ordering::Relaxed)
    ));
    let _ = fs::remove_dir_all(&root);
    let home = root.join("home");
    let repo = home.join(".dotfiles");
    fs::create_dir_all(&repo).unwrap();

    let mut config = Config::default();
    config.core.repo = repo.to_string_lossy().to_string();
    config.git.auto_commit = false;
    Self {
      root,
      ctx: Context {
        config,
        repo_path: repo,
        home_path: home,
      },
    }
  }

  fn home(&self, path: &str) -> PathBuf {
    self.ctx.home_path.join(path)
  }

  fn repo(&self, path: &str) -> PathBuf {
    self.ctx.repo_path.join(path)
  }

  fn write(&self, path: &Path, content: &str) {
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, content).unwrap();
  }

  fn create_profile(&self, name: &str) {
    let mut profiles = Profiles::load(&self.ctx).unwrap();
    profiles
      .profiles
      .insert(name.to_string(), ProfileDef::default());
    profiles.save(&self.ctx).unwrap();
  }

  fn add(&self, paths: &[&str]) -> anyhow::Result<()> {
    self.add_with(paths, false)
  }

  fn add_with(&self, paths: &[&str], nolink: bool) -> anyhow::Result<()> {
    add::run(
      &self.ctx,
      AddArgs {
        paths: Some(
          paths
            .iter()
            .map(|path| self.home(path).display().to_string())
            .collect(),
        ),
        profile: Some("no-profile".to_string()),
        dry_run: false,
        quiet: true,
        force: false,
        nolink,
        ..Default::default()
      },
    )
  }

  fn apply(&self, check: bool) -> anyhow::Result<()> {
    apply::run(
      &self.ctx,
      ApplyArgs {
        check,
        dry_run: false,
        force: false,
        verbose: false,
        quiet: true,
        ..Default::default()
      },
    )
  }

  fn restore(&self, path: &str, profile: Option<&str>) -> anyhow::Result<()> {
    restore::run(
      &self.ctx,
      vec![path.to_string()],
      RestoreArgs {
        profile: profile.map(str::to_string),
        all: false,
        dry_run: false,
        quiet: true,
        force: false,
      },
    )
  }

  fn unlink(&self, path: &str, profile: Option<&str>) {
    unlink::run(
      &self.ctx,
      vec![path.to_string()],
      false,
      UnlinkArgs {
        profile: profile.map(str::to_string),
        dry_run: false,
        quiet: true,
        force: true,
      },
    )
    .unwrap();
  }

  fn purge(&self, path: &str, profile: Option<&str>) {
    del::run(
      &self.ctx,
      Some(path.to_string()),
      DelArgs {
        profile: profile.map(str::to_string),
        all: false,
        dry_run: false,
        quiet: true,
        force: true,
        purge: true,
      },
    )
    .unwrap();
  }
}

impl Drop for Fixture {
  fn drop(&mut self) {
    let _ = fs::remove_dir_all(&self.root);
  }
}

fn read(path: &Path) -> String {
  fs::read_to_string(path).unwrap()
}

#[test]
fn restore_keeps_an_unmanaged_home_file() {
  let f = Fixture::new();
  f.write(&f.repo("common/.a"), "repo");
  f.write(&f.home(".a"), "user");

  assert!(f.restore(".a", None).is_err());

  assert_eq!(read(&f.home(".a")), "user");
  assert_eq!(read(&f.repo("common/.a")), "repo");
}

#[test]
fn restore_of_a_directory_with_a_conflict_changes_nothing() {
  let f = Fixture::new();
  f.write(&f.repo("common/.d/1"), "repo 1");
  f.write(&f.repo("common/.d/2"), "repo 2");
  f.write(&f.home(".d/2"), "user 2");

  let result = restore::run(
    &f.ctx,
    vec![".d/1".to_string(), ".d/2".to_string()],
    RestoreArgs {
      profile: None,
      all: false,
      dry_run: false,
      quiet: true,
      force: false,
    },
  );

  assert!(result.is_err());
  assert!(f.repo("common/.d/1").exists());
  assert_eq!(read(&f.home(".d/2")), "user 2");
}

#[test]
fn restore_of_an_inactive_variant_keeps_the_active_link() {
  let f = Fixture::new();
  f.create_profile("work");
  f.write(&f.home(".a"), "common");
  f.add(&[".a"]).unwrap();
  f.write(&f.repo("profiles/work/.a"), "work");

  assert!(f.restore(".a", Some("work")).is_err());

  assert!(is_symlink_to(&f.home(".a"), &f.repo("common/.a")));
  assert!(f.repo("profiles/work/.a").exists());
}

#[test]
fn unlink_and_group_unlink_keep_foreign_symlinks() {
  let f = Fixture::new();
  f.write(&f.repo("common/.a"), "repo");
  f.write(&f.home("mine"), "user");
  symlink(f.home("mine"), f.home(".a")).unwrap();
  group::run(
    &f.ctx,
    &GroupMode::Create {
      name: "g".to_string(),
      files: vec![".a".to_string()],
    },
  )
  .unwrap();

  f.unlink(".a", None);
  assert!(is_symlink_to(&f.home(".a"), &f.home("mine")));

  group::run(
    &f.ctx,
    &GroupMode::Unlink {
      name: "g".to_string(),
    },
  )
  .unwrap();
  assert!(is_symlink_to(&f.home(".a"), &f.home("mine")));
}

#[test]
fn unlink_and_del_of_an_inactive_variant_keep_the_active_link() {
  let f = Fixture::new();
  f.create_profile("work");
  f.write(&f.home(".a"), "common");
  f.add(&[".a"]).unwrap();
  f.write(&f.repo("profiles/work/.a"), "work");

  f.unlink(".a", Some("work"));
  assert!(is_symlink_to(&f.home(".a"), &f.repo("common/.a")));

  f.purge(".a", Some("work"));
  assert!(is_symlink_to(&f.home(".a"), &f.repo("common/.a")));
  assert!(!f.repo("profiles/work/.a").exists());
}

#[test]
fn del_of_the_active_variant_links_the_shared_file() {
  let f = Fixture::new();
  f.create_profile("work");
  let mut profiles = Profiles::load(&f.ctx).unwrap();
  profiles.active = Some("work".to_string());
  profiles.save(&f.ctx).unwrap();
  f.write(&f.repo("common/.a"), "common");
  f.write(&f.repo("profiles/work/.a"), "work");
  f.apply(false).unwrap();

  f.purge(".a", None);

  assert!(is_symlink_to(&f.home(".a"), &f.repo("common/.a")));
}

#[test]
fn del_forgets_the_file_in_groups_and_mv_follows_it() {
  let f = Fixture::new();
  f.write(&f.home(".a"), "a");
  f.write(&f.home(".b"), "b");
  f.add(&[".a", ".b"]).unwrap();
  group::run(
    &f.ctx,
    &GroupMode::Create {
      name: "g".to_string(),
      files: vec![".a".to_string(), ".b".to_string()],
    },
  )
  .unwrap();

  mv::run(
    &f.ctx,
    MvArgs {
      source: Some(".a".to_string()),
      dest: Some(".c".to_string()),
      dry_run: false,
      quiet: true,
    },
  )
  .unwrap();
  f.purge(".b", None);

  let groups: serde_json::Value =
    serde_json::from_str(&read(&f.repo(".tildr/groups.json"))).unwrap();
  assert_eq!(groups["groups"]["g"], serde_json::json!([".c"]));
}

#[test]
fn add_rejects_the_repository_and_directories_that_contain_it() {
  let f = Fixture::new();
  f.write(&f.repo("common/.a"), "repo");

  for path in ["", ".dotfiles", ".dotfiles/common", ".dotfiles/common/.a"] {
    assert!(f.add(&[path]).is_err(), "accepted '{path}'");
  }

  assert_eq!(read(&f.repo("common/.a")), "repo");
  assert!(!f.repo("common/.dotfiles").exists());
}

#[test]
fn add_checks_every_file_before_moving_the_first() {
  let f = Fixture::new();
  f.write(&f.home(".new"), "new");
  f.write(&f.home(".taken"), "home");
  f.write(&f.repo("common/.taken"), "repo");

  assert!(f.add(&[".new", ".taken"]).is_err());

  assert!(!f.home(".new").is_symlink());
  assert!(!f.repo("common/.new").exists());
}

#[test]
fn add_nolink_stays_unlinked_and_only_ignores_that_path() {
  let f = Fixture::new();
  f.write(&f.home(".config/app/x"), "nested");
  f.write(&f.home("x"), "top");
  f.write(&f.home(".other/x"), "other");
  f.add_with(&[".config/app/x", "x"], true).unwrap();
  f.add(&[".other/x"]).unwrap();

  f.apply(false).unwrap();

  assert!(f.home(".config/app/x").symlink_metadata().is_err());
  assert!(f.home("x").symlink_metadata().is_err());
  assert!(is_symlink_to(
    &f.home(".other/x"),
    &f.repo("common/.other/x")
  ));
}

#[test]
fn links_whose_source_left_the_repository_are_reported_and_removed() {
  let f = Fixture::new();
  f.write(&f.home(".a"), "a");
  f.write(&f.home(".b"), "b");
  f.add(&[".a", ".b"]).unwrap();
  fs::remove_file(f.repo("common/.a")).unwrap();

  assert!(f.apply(true).is_err());
  assert!(
    status::run(
      &f.ctx,
      StatusArgs {
        json: false,
        counter: false,
        all: false,
        less: false,
        profile: None,
      },
    )
    .is_err()
  );

  f.apply(false).unwrap();
  assert!(f.home(".a").symlink_metadata().is_err());
  assert!(is_symlink_to(&f.home(".b"), &f.repo("common/.b")));
  f.apply(true).unwrap();
}

#[test]
fn apply_force_keeps_a_file_reached_through_a_linked_directory() {
  let f = Fixture::new();
  f.write(&f.repo("common/.d/file"), "repo");
  symlink(f.repo("common/.d"), f.home(".d")).unwrap();

  apply::run(
    &f.ctx,
    ApplyArgs {
      check: false,
      dry_run: false,
      force: true,
      verbose: false,
      quiet: true,
      ..Default::default()
    },
  )
  .unwrap();

  assert_eq!(read(&f.repo("common/.d/file")), "repo");
}

#[test]
fn dry_run_never_asks_for_confirmation() {
  let f = Fixture::new();
  f.write(&f.home(".a"), "a");
  f.add(&[".a"]).unwrap();

  // Without a terminal answer, a confirmation would fail as "Aborted".
  del::run(
    &f.ctx,
    None,
    DelArgs {
      profile: None,
      all: true,
      dry_run: true,
      quiet: true,
      force: false,
      purge: false,
    },
  )
  .unwrap();
  assert!(f.repo("common/.a").exists());
}
