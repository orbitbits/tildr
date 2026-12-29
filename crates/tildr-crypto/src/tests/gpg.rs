#![cfg(unix)]

use crate::{BundleState, EncryptManifest, GpgIntegration, Recipient};
use std::{
  fs,
  os::unix::fs::{DirBuilderExt, PermissionsExt, symlink},
  path::{Path, PathBuf},
  process::{Command, Stdio},
  sync::atomic::{AtomicU64, Ordering},
  time::{Duration, SystemTime},
};

const KEY: &str = "tildr-test@example.invalid";

struct Fixture {
  root: PathBuf,
  home: PathBuf,
  repo: PathBuf,
}

impl Fixture {
  fn new() -> Self {
    static NEXT_ID: AtomicU64 = AtomicU64::new(0);

    // Short path: the gpg-agent socket lives in it and has a length limit.
    let root = std::env::temp_dir().join(format!(
      "tldr-{}-{}",
      std::process::id(),
      NEXT_ID.fetch_add(1, Ordering::Relaxed)
    ));
    let _ = fs::remove_dir_all(&root);
    let home = root.join("home");
    let repo = home.join(".dotfiles");
    fs::create_dir_all(repo.join("common")).unwrap();
    Self { root, home, repo }
  }

  /// An integration with a throwaway key, or `None` where gpg cannot make one.
  fn gpg(&self) -> Option<GpgIntegration> {
    let gnupg_home = self.root.join("g");
    fs::DirBuilder::new()
      .mode(0o700)
      .create(&gnupg_home)
      .unwrap();
    let created = Command::new("gpg")
      .arg("--homedir")
      .arg(&gnupg_home)
      .args(["--batch", "--passphrase", "", "--quick-gen-key", KEY])
      .stderr(Stdio::null())
      .status()
      .is_ok_and(|status| status.success());
    if !created {
      eprintln!("skipped: gpg could not create a test key");
      return None;
    }

    let mut gpg = GpgIntegration::new(&self.repo);
    gpg.gnupg_home = Some(gnupg_home);
    Some(gpg)
  }

  fn managed_secret(&self, name: &str, content: &str) {
    let source = self.repo.join("common").join(name);
    fs::write(&source, content).unwrap();
    symlink(&source, self.home.join(name)).unwrap();
  }
}

impl Drop for Fixture {
  fn drop(&mut self) {
    let _ = Command::new("gpgconf")
      .arg("--homedir")
      .arg(self.root.join("g"))
      .args(["--kill", "all"])
      .stderr(Stdio::null())
      .status();
    let _ = fs::remove_dir_all(&self.root);
  }
}

fn entries(names: &[&str]) -> Vec<String> {
  names.iter().map(|name| name.to_string()).collect()
}

fn set_modified(path: &Path, time: SystemTime) {
  fs::File::options()
    .write(true)
    .open(path)
    .unwrap()
    .set_modified(time)
    .unwrap();
}

#[test]
fn bundle_holds_the_content_of_a_managed_file() {
  let f = Fixture::new();
  let Some(gpg) = f.gpg() else { return };
  f.managed_secret(".token", "top secret");
  let names = entries(&[".token"]);

  gpg.encrypt(&names, &f.home, Recipient::Key(KEY)).unwrap();

  let other = f.root.join("other");
  fs::create_dir(&other).unwrap();
  let bundle = gpg.decrypt(&names, &other).unwrap();
  assert!(bundle.link_only().is_empty());
  assert_eq!(bundle.install(&other, false).unwrap(), 1);

  let restored = other.join(".token");
  assert_eq!(fs::read_to_string(&restored).unwrap(), "top secret");
  assert_eq!(
    fs::metadata(&restored).unwrap().permissions().mode() & 0o777,
    0o600
  );
  assert_eq!(
    gpg.bundle_state(&names, &other).unwrap(),
    BundleState::Current
  );
}

#[test]
fn encrypt_leaves_no_plaintext_and_keeps_the_bundle_on_failure() {
  let f = Fixture::new();
  let Some(gpg) = f.gpg() else { return };
  f.managed_secret(".token", "top secret");
  let names = entries(&[".token"]);
  let leftover = f.repo.join(".tildr/encrypt.tar");
  gpg.encrypt(&names, &f.home, Recipient::Key(KEY)).unwrap();
  let before = fs::read(gpg.bundle_path()).unwrap();
  fs::write(&leftover, "old plaintext").unwrap();

  assert!(
    gpg
      .encrypt(&names, &f.home, Recipient::Key("nobody@example.invalid"))
      .is_err()
  );

  assert_eq!(fs::read(gpg.bundle_path()).unwrap(), before);
  assert!(!leftover.exists());
  let mut files: Vec<String> = fs::read_dir(f.repo.join(".tildr"))
    .unwrap()
    .map(|entry| entry.unwrap().file_name().into_string().unwrap())
    .collect();
  files.sort();
  assert_eq!(files, [".gitignore", "encrypted-format", "encrypted.gpg"]);
}

#[test]
fn decrypt_keeps_local_changes_unless_told_to_overwrite() {
  let f = Fixture::new();
  let Some(gpg) = f.gpg() else { return };
  f.managed_secret(".token", "encrypted");
  let names = entries(&[".token"]);
  gpg.encrypt(&names, &f.home, Recipient::Key(KEY)).unwrap();
  fs::write(f.home.join(".token"), "edited later").unwrap();

  let bundle = gpg.decrypt(&names, &f.home).unwrap();
  assert_eq!(bundle.conflicts(), [Path::new(".token")]);

  assert_eq!(bundle.install(&f.home, false).unwrap(), 0);
  assert_eq!(
    fs::read_to_string(f.home.join(".token")).unwrap(),
    "edited later"
  );

  assert_eq!(bundle.install(&f.home, true).unwrap(), 1);
  assert_eq!(
    fs::read_to_string(f.home.join(".token")).unwrap(),
    "encrypted"
  );
  // The managed symlink is written through, not replaced.
  assert!(f.home.join(".token").is_symlink());
}

#[test]
fn bundle_state_never_asks_to_rebuild_without_every_file() {
  let f = Fixture::new();
  let gpg = GpgIntegration::new(&f.repo);
  fs::write(f.home.join(".here"), "a").unwrap();
  fs::create_dir_all(f.repo.join(".tildr")).unwrap();
  fs::write(gpg.bundle_path(), "bundle").unwrap();

  let now = SystemTime::now();
  set_modified(&gpg.bundle_path(), now);
  set_modified(&f.home.join(".here"), now - Duration::from_secs(60));

  assert_eq!(
    gpg
      .bundle_state(&entries(&[".here", ".absent"]), &f.home)
      .unwrap(),
    BundleState::Incomplete(entries(&[".absent"]))
  );
  assert_eq!(
    gpg.bundle_state(&entries(&[".here"]), &f.home).unwrap(),
    BundleState::Current
  );

  set_modified(&f.home.join(".here"), now + Duration::from_secs(60));
  assert_eq!(
    gpg.bundle_state(&entries(&[".here"]), &f.home).unwrap(),
    BundleState::Stale
  );
}

#[test]
fn bundle_without_format_is_stale_when_it_may_hold_only_links() {
  let f = Fixture::new();
  let gpg = GpgIntegration::new(&f.repo);
  f.managed_secret(".token", "secret");
  fs::create_dir_all(f.repo.join(".tildr")).unwrap();
  fs::write(gpg.bundle_path(), "bundle").unwrap();
  set_modified(
    &gpg.bundle_path(),
    SystemTime::now() + Duration::from_secs(60),
  );

  assert_eq!(
    gpg.bundle_state(&entries(&[".token"]), &f.home).unwrap(),
    BundleState::Stale
  );
}

#[test]
fn manifest_follows_a_renamed_file() {
  let f = Fixture::new();
  let manifest = EncryptManifest::new(&f.repo);
  manifest.add(".a").unwrap();
  manifest.add(".b").unwrap();

  assert!(manifest.rename(".a", ".c").unwrap());
  assert!(!manifest.rename(".a", ".d").unwrap());
  assert_eq!(manifest.entries().unwrap(), [".c", ".b"]);
}
