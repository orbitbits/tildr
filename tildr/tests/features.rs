//! Commands of the real binary, in a throwaway HOME.
#![cfg(unix)]

use serde_json::Value;
use std::{
  fs,
  os::unix::fs::{DirBuilderExt, symlink},
  path::{Path, PathBuf},
  process::{Command, Output, Stdio},
  sync::atomic::{AtomicU64, Ordering},
};

const KEY: &str = "tildr-test@example.invalid";

struct Machine {
  root: PathBuf,
}

impl Machine {
  /// A HOME with an initialized repository.
  fn new() -> Self {
    let machine = Self::empty();
    machine.ok(&["init", "--quiet"]);
    machine
  }

  fn empty() -> Self {
    static NEXT_ID: AtomicU64 = AtomicU64::new(0);

    // Short path: the gpg-agent socket lives in it and has a length limit.
    let root = std::env::temp_dir().join(format!(
      "tldrf-{}-{}",
      std::process::id(),
      NEXT_ID.fetch_add(1, Ordering::Relaxed)
    ));
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(root.join("home")).unwrap();
    Self {
      root: root.canonicalize().unwrap(),
    }
  }

  fn home(&self, path: &str) -> PathBuf {
    self.root.join("home").join(path)
  }

  fn repo(&self, path: &str) -> PathBuf {
    self.home(".dotfiles").join(path)
  }

  fn write(&self, path: &str, content: &str) {
    let path = self.home(path);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, content).unwrap();
  }

  fn command(&self, program: impl AsRef<std::ffi::OsStr>) -> Command {
    let mut command = Command::new(program);
    command
      .current_dir(self.home(""))
      .env("HOME", self.home(""))
      .env("XDG_CONFIG_HOME", self.root.join("config"))
      .env("XDG_DATA_HOME", self.root.join("data"))
      .env("GNUPGHOME", self.root.join("g"))
      .env("GIT_CONFIG_GLOBAL", "/dev/null")
      .env("GIT_CONFIG_NOSYSTEM", "1")
      .env("NO_COLOR", "1")
      .env_remove("GIT_INDEX_FILE")
      .env_remove("GIT_DIR")
      .env_remove("DISPLAY")
      .env_remove("WAYLAND_DISPLAY")
      .stdin(Stdio::null());
    for role in ["AUTHOR", "COMMITTER"] {
      command
        .env(format!("GIT_{role}_NAME"), "Test")
        .env(format!("GIT_{role}_EMAIL"), "test@example.invalid");
    }
    command
  }

  fn run(&self, args: &[&str]) -> Output {
    self
      .command(env!("CARGO_BIN_EXE_tildr"))
      .args(args)
      .output()
      .unwrap()
  }

  /// Run a command that must succeed, and return what it printed.
  fn ok(&self, args: &[&str]) -> String {
    let output = self.run(args);
    assert!(output.status.success(), "{args:?}: {}", text(&output));
    text(&output)
  }

  /// Run a command that must fail, and return what it printed.
  fn fails(&self, args: &[&str]) -> String {
    let output = self.run(args);
    assert!(!output.status.success(), "{args:?}: {}", text(&output));
    text(&output)
  }

  fn json(&self, args: &[&str]) -> Value {
    serde_json::from_slice(&self.run(args).stdout).unwrap()
  }

  fn git(&self, args: &[&str]) -> String {
    let output = self
      .command("git")
      .arg("-C")
      .arg(self.repo(""))
      .args(args)
      .output()
      .unwrap();
    assert!(output.status.success(), "git {args:?}: {}", text(&output));
    text(&output)
  }

  /// Use a throwaway key for secrets. Returns false where gpg cannot make one.
  fn create_key(&self) -> bool {
    fs::DirBuilder::new()
      .mode(0o700)
      .create(self.root.join("g"))
      .unwrap();
    let created = self
      .command("gpg")
      .args(["--batch", "--passphrase", "", "--quick-gen-key", KEY])
      .stderr(Stdio::null())
      .status()
      .is_ok_and(|status| status.success());
    if !created {
      eprintln!("skipped: gpg could not create a test key");
      return false;
    }
    self.ok(&["config", "set", "crypto.mode", "asymmetric"]);
    self.ok(&["config", "set", "crypto.gpg_key", KEY]);
    true
  }

  /// The active profile, as shown to the user.
  fn active(&self) -> String {
    self.ok(&["profile", "current"])
  }
}

impl Drop for Machine {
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

fn text(output: &Output) -> String {
  format!(
    "{}{}",
    String::from_utf8_lossy(&output.stdout),
    String::from_utf8_lossy(&output.stderr)
  )
}

fn read(path: impl AsRef<Path>) -> String {
  fs::read_to_string(path).unwrap()
}

fn is_link(path: impl AsRef<Path>) -> bool {
  path.as_ref().is_symlink()
}

/// Put a regular file where the link was, as some programs do when saving.
fn replace_link(machine: &Machine, path: &str, content: &str) {
  fs::remove_file(machine.home(path)).unwrap();
  machine.write(path, content);
}

// --- diff ---

#[test]
fn diff_shows_what_changed_in_home() {
  let m = Machine::new();
  m.write(".a", "one\ntwo\n");
  m.write(".b", "same\n");
  m.ok(&["add", ".a", ".b"]);
  assert!(m.ok(&["diff"]).contains("No differences"));

  replace_link(&m, ".a", "one\nthree\n");
  fs::remove_file(m.home(".b")).unwrap();

  let all = m.ok(&["diff"]);
  assert!(all.contains("--- ~/.a (repository, no profile)"), "{all}");
  assert!(all.contains("+++ ~/.a (HOME)"), "{all}");
  assert!(all.contains("\n-two\n+three\n"), "{all}");
  assert!(all.contains("~/.b is not in HOME"), "{all}");
  assert!(!m.ok(&["diff", ".a"]).contains(".b"));
  assert!(m.fails(&["diff", ".missing"]).contains("not managed"));
}

#[test]
fn diff_compares_two_profiles() {
  let m = Machine::new();
  m.write(".a", "common\n");
  m.write(".b", "only here\n");
  m.ok(&["add", ".a", ".b"]);
  m.ok(&["profile", "create", "work"]);
  m.ok(&["profile", "add", "no-profile", "-f", ".a", "--to", "work"]);
  fs::write(m.repo("profiles/work/.a"), "work\n").unwrap();

  let diff = m.ok(&["diff", "--profile", "no-profile", "--profile", "work"]);
  assert!(diff.contains("-common\n+work"), "{diff}");
  assert!(
    diff.contains("Only in repository, no profile: ~/.b"),
    "{diff}"
  );
  assert!(
    m.fails(&["diff", "--profile", "missing"])
      .contains("not found")
  );
}

// --- adopt ---

#[test]
fn adopt_takes_the_home_version_and_links_it() {
  let m = Machine::new();
  m.write(".a", "old");
  m.ok(&["add", ".a"]);
  replace_link(&m, ".a", "new");

  let preview = m.ok(&["adopt", "--all", "--dry-run"]);
  assert!(preview.contains("Would adopt"), "{preview}");
  assert_eq!(read(m.repo("common/.a")), "old");

  // Without a terminal nobody can answer the question.
  m.fails(&["adopt", ".a"]);
  assert_eq!(read(m.home(".a")), "new");

  m.ok(&["adopt", ".a", "--force"]);
  assert!(is_link(m.home(".a")));
  assert_eq!(read(m.repo("common/.a")), "new");
  assert_eq!(m.git(&["show", "HEAD~1:common/.a"]), "old");
  assert!(m.ok(&["adopt", "--all"]).contains("Nothing to adopt"));
}

#[test]
fn adopt_refuses_what_is_not_a_regular_file() {
  let m = Machine::new();
  m.write(".a", "repo");
  m.write("other", "user");
  m.ok(&["add", ".a"]);

  fs::remove_file(m.home(".a")).unwrap();
  assert!(
    m.fails(&["adopt", ".a", "--force"])
      .contains("nothing to adopt")
  );
  symlink(m.home("other"), m.home(".a")).unwrap();
  assert!(
    m.fails(&["adopt", ".a", "--force"])
      .contains("nothing to adopt")
  );
  assert_eq!(read(m.repo("common/.a")), "repo");
}

// --- prune ---

#[test]
fn prune_removes_only_links_whose_file_is_gone() {
  let m = Machine::new();
  for file in [".a", ".b", ".config/app/c"] {
    m.write(file, file);
  }
  m.ok(&["add", ".a", ".b", ".config/app/c"]);
  fs::remove_file(m.repo("common/.a")).unwrap();
  symlink(m.repo("common/gone"), m.home(".config/app/old")).unwrap();
  symlink(m.home("nowhere"), m.home(".mine")).unwrap();
  fs::create_dir_all(m.home("far/away")).unwrap();
  symlink(m.repo("common/gone"), m.home("far/away/old")).unwrap();

  m.ok(&["prune", "--dry-run"]);
  assert!(is_link(m.home(".a")));

  m.ok(&["prune"]);
  assert!(!is_link(m.home(".a")));
  assert!(!is_link(m.home(".config/app/old")));
  assert!(is_link(m.home(".b")) && is_link(m.home(".mine")));

  assert!(is_link(m.home("far/away/old")));
  m.ok(&["prune", "--deep"]);
  assert!(!is_link(m.home("far/away/old")));
  assert!(is_link(m.home(".mine")));
}

// --- undo ---

#[test]
fn undo_add_gives_the_file_back() {
  let m = Machine::new();
  m.write(".first", "1");
  m.ok(&["add", ".first"]);
  m.write(".a", "content");
  m.ok(&["add", ".a"]);

  m.ok(&["undo", "--dry-run"]);
  assert!(is_link(m.home(".a")));

  m.ok(&["undo", "--force"]);
  assert!(!is_link(m.home(".a")));
  assert_eq!(read(m.home(".a")), "content");
  assert!(!m.repo("common/.a").exists());
  assert!(is_link(m.home(".first")));
}

#[test]
fn undo_twice_goes_back_two_operations() {
  let m = Machine::new();
  for file in [".x", ".a", ".b"] {
    m.write(file, file);
    m.ok(&["add", file]);
  }

  m.ok(&["undo", "--force"]);
  m.ok(&["undo", "--force"]);
  assert!(!is_link(m.home(".a")) && !is_link(m.home(".b")));
  assert!(is_link(m.home(".x")));
}

#[test]
fn undo_restore_delete_and_move() {
  let m = Machine::new();
  m.write(".a", "a content that is long enough to detect a move");
  m.ok(&["add", ".a"]);

  m.ok(&["restore", ".a"]);
  assert!(!is_link(m.home(".a")));
  m.ok(&["undo", "--force"]);
  assert!(is_link(m.home(".a")));

  m.ok(&["del", ".a", "--force", "--purge"]);
  assert!(!m.home(".a").exists());
  m.ok(&["undo", "--force"]);
  assert!(read(m.home(".a")).starts_with("a content"));

  m.ok(&["mv", ".a", ".b"]);
  m.ok(&["undo", "--force"]);
  assert!(is_link(m.home(".a")));
  assert!(!is_link(m.home(".b")) && !m.home(".b").exists());
}

#[test]
fn undo_keeps_changes_that_are_not_committed() {
  let m = Machine::new();
  for file in [".x", ".a"] {
    m.write(file, file);
    m.ok(&["add", file]);
  }
  fs::write(m.home(".a"), "edited").unwrap();

  let message = m.fails(&["undo", "--force"]);
  assert!(message.contains("was not undone"), "{message}");
  assert!(is_link(m.home(".a")));
  assert_eq!(read(m.home(".a")), "edited");
}

#[test]
fn undo_refuses_commits_made_by_the_user() {
  let m = Machine::new();
  m.write(".x", "x");
  m.ok(&["add", ".x"]);
  fs::write(m.home(".x"), "edited").unwrap();
  m.git(&["commit", "-am", "my change"]);

  assert!(
    m.fails(&["undo", "--force"])
      .contains("not made by Tildr: 'my change'")
  );
}

// --- log and why ---

#[test]
fn log_follows_the_logical_path() {
  let m = Machine::new();
  m.write(".a", "one");
  m.write(".b", "other");
  m.ok(&["add", ".a"]);
  m.ok(&["add", ".b"]);
  m.ok(&["profile", "create", "work"]);
  m.ok(&["profile", "mv", "no-profile", "-f", ".a", "--to", "work"]);

  let log = m.ok(&["log", ".a"]);
  assert_eq!(log.lines().count(), 2, "{log}");
  assert!(
    log.contains("profile mv") && log.contains("add .a"),
    "{log}"
  );
  assert_eq!(m.ok(&["log", "~/.a", "-n", "1"]).lines().count(), 1);
  assert!(m.ok(&["log", ".b", "--patch"]).contains("+other"));
  assert!(m.fails(&["log", ".missing"]).contains("No history"));
}

#[test]
fn why_explains_the_active_variant() {
  let m = Machine::new();
  m.write(".a", "common");
  m.ok(&["add", ".a"]);
  m.ok(&["profile", "create", "work"]);
  m.ok(&["profile", "add", "no-profile", "-f", ".a", "--to", "work"]);

  let inactive = m.json(&["why", ".a", "--json"]);
  assert_eq!(inactive["candidates"][0]["source"], "common/.a");
  assert_eq!(inactive["candidates"][0]["state"], "active");
  assert_eq!(inactive["other_profiles"][0], "work");

  m.ok(&["profile", "set", "work"]);
  let active = m.json(&["why", "~/.a", "--json"]);
  assert_eq!(active["active_profile"], "work");
  assert_eq!(active["profile_reason"], "chosen on this machine");
  assert_eq!(active["candidates"][0]["source"], "profiles/work/.a");
  assert_eq!(active["candidates"][1]["state"], "shadowed");
  assert_eq!(active["home"], "linked");

  m.write(".b", "stored only");
  m.ok(&["add", ".b", "--nolink"]);
  assert!(m.ok(&["why", ".b"]).contains(".tildrignore"));
  assert!(m.ok(&["why", ".unknown"]).contains("No file is active"));
}

// --- secrets ---

#[test]
fn add_refuses_secrets_without_an_answer() {
  let m = Machine::new();
  let token = format!("token = ghp_{}\n", "a1B2".repeat(9));
  m.write(".tool.toml", &token);
  m.write(".env", "PASSWORD=1");
  m.write(".env.example", "PASSWORD=");

  for file in [".tool.toml", ".env"] {
    let message = m.fails(&["add", file]);
    assert!(message.contains("Nothing was changed"), "{message}");
    assert!(!is_link(m.home(file)));
  }
  m.ok(&["add", ".env.example"]);
  m.ok(&["add", ".tool.toml", "--allow-secrets"]);
  assert!(is_link(m.home(".tool.toml")));
}

#[test]
fn add_secret_never_commits_the_plaintext() {
  let m = Machine::new();
  if !m.create_key() {
    return;
  }
  m.write(".first", "1");
  m.ok(&["add", ".first"]);
  m.write(".token", "top-secret");
  m.ok(&["add", ".token", "--secret"]);

  assert!(is_link(m.home(".token")));
  let tracked = m.git(&["log", "--all", "--name-only", "--format="]);
  assert!(tracked.contains(".tildr/encrypted.gpg"), "{tracked}");
  assert!(!tracked.contains("common/.token"), "{tracked}");

  let undo = m.fails(&["undo", "--force"]);
  assert!(undo.contains("encrypted secrets"), "{undo}");
}

#[test]
fn a_managed_file_can_become_a_secret() {
  let m = Machine::new();
  if !m.create_key() {
    return;
  }
  m.write(".token", "top-secret");
  m.ok(&["add", ".token"]);
  m.ok(&["add", ".token", "--secret"]);
  assert!(!m.git(&["ls-files"]).contains("common/.token"));
}

#[test]
fn secret_status_reports_each_file() {
  let m = Machine::new();
  if !m.create_key() {
    return;
  }
  for file in [".one", ".two", ".three"] {
    m.write(file, file);
    m.ok(&["secret", "add", file]);
  }
  m.ok(&["secret", "status"]);
  m.ok(&["secret", "status", "--verify"]);

  let bundle = fs::metadata(m.repo(".tildr/encrypted.gpg")).unwrap();
  let later = bundle.modified().unwrap() + std::time::Duration::from_secs(5);
  fs::write(m.home(".one"), "changed").unwrap();
  // Newer, but with the same content.
  for file in [".one", ".two"] {
    let file = fs::File::options().write(true).open(m.home(file)).unwrap();
    file.set_modified(later).unwrap();
  }
  fs::remove_file(m.home(".three")).unwrap();

  let states = |arguments: &[&str]| -> Vec<String> {
    m.json(arguments)
      .as_array()
      .unwrap()
      .iter()
      .map(|entry| entry["status"].as_str().unwrap().to_string())
      .collect()
  };
  assert_eq!(
    states(&["secret", "status", "--json"]),
    ["changed", "changed", "missing"]
  );
  assert_eq!(
    states(&["secret", "status", "--verify", "--json"]),
    ["changed", "current", "missing"]
  );
  m.fails(&["secret", "status"]);
}

// --- profile match ---

#[test]
fn a_rule_chooses_the_profile_until_the_machine_does() {
  let m = Machine::new();
  m.write(".a", "common");
  m.ok(&["add", ".a"]);
  for profile in ["work", "home"] {
    m.ok(&["profile", "create", profile]);
  }
  m.ok(&["profile", "add", "no-profile", "-f", ".a", "--to", "work"]);

  m.fails(&["profile", "match", "work"]);
  m.ok(&["profile", "match", "home", "--host", "no-such-host-*"]);
  assert!(m.active().contains("No profile"));

  m.ok(&["profile", "match", "work", "--os", std::env::consts::OS]);
  assert!(m.active().contains("Active profile: work (matches"));
  assert_eq!(
    fs::read_link(m.home(".a")).unwrap(),
    m.repo("profiles/work/.a")
  );

  m.ok(&["profile", "set", "home"]);
  assert!(m.active().contains("home (chosen on this machine)"));
  m.ok(&["profile", "set", "--auto"]);
  assert!(m.active().contains("work (matches"));

  // Renaming follows the rule instead of turning it into a choice.
  m.ok(&["profile", "rename", "work", "office"]);
  assert!(m.active().contains("office (matches"));

  let profiles = m.json(&["profile", "list", "--json"]);
  assert_eq!(profiles[1]["name"], "office");
  assert_eq!(profiles[1]["files"][0], "~/.a");
  assert_eq!(profiles[1]["match"][0]["os"], std::env::consts::OS);

  m.ok(&["profile", "match", "office", "--clear"]);
  assert!(m.active().contains("No profile"));
}

// --- hooks ---

#[test]
fn hooks_run_after_links_change() {
  let m = Machine::new();
  m.write(".a", "a");
  m.ok(&["add", ".a"]);
  m.ok(&["hook", "add", "apply", "echo ran >> hook.log"]);

  m.ok(&["apply"]);
  assert!(!m.home("hook.log").exists(), "nothing changed");

  let relink = |arguments: &[&str]| {
    fs::remove_file(m.home(".a")).unwrap();
    m.ok(arguments)
  };
  relink(&["apply", "--no-hooks"]);
  assert!(!m.home("hook.log").exists());
  relink(&["apply"]);
  assert_eq!(read(m.home("hook.log")), "ran\n");

  m.ok(&["hook", "rm", "1"]);
  relink(&["apply"]);
  assert_eq!(read(m.home("hook.log")), "ran\n");
}

#[test]
fn hooks_of_a_cloned_repository_wait_for_approval() {
  let m = Machine::new();
  m.write(".a", "a");
  m.ok(&["add", ".a"]);
  m.ok(&["hook", "add", "apply", "echo ran >> hook.log"]);

  let other = Machine::empty();
  let source = m.repo("");
  let import = other.ok(&["import", source.to_str().unwrap()]);
  assert!(is_link(other.home(".a")));
  assert!(import.contains("were not run"), "{import}");
  assert!(!other.home("hook.log").exists());
  assert!(other.ok(&["hook", "list"]).contains("not approved"));

  other.fails(&["hook", "approve"]);
  other.ok(&["hook", "approve", "--force"]);
  fs::remove_file(other.home(".a")).unwrap();
  other.ok(&["apply"]);
  assert_eq!(read(other.home("hook.log")), "ran\n");

  // A changed command is another command.
  let hooks = other.repo(".tildr/hooks.json");
  fs::write(&hooks, read(&hooks).replace("echo ran", "echo changed")).unwrap();
  fs::remove_file(other.home(".a")).unwrap();
  other.ok(&["apply"]);
  assert_eq!(read(other.home("hook.log")), "ran\n");
}

#[test]
fn a_failing_hook_does_not_fail_the_command() {
  let m = Machine::new();
  m.write(".a", "a");
  m.ok(&["add", ".a"]);
  m.ok(&["hook", "add", "apply", "exit 3"]);
  fs::remove_file(m.home(".a")).unwrap();
  assert!(m.ok(&["apply"]).contains("Hook failed"));
  assert!(is_link(m.home(".a")));
}

// --- sync ---

#[test]
fn sync_warns_about_new_secrets_and_runs_its_hooks() {
  let m = Machine::new();
  m.write(".a", "a");
  m.ok(&["add", ".a"]);
  let remote = m.root.join("remote.git");
  let remote = remote.to_str().unwrap();
  m.git(&["init", "--bare", "--quiet", remote]);
  m.git(&["remote", "add", "origin", remote]);
  m.git(&["push", "--quiet", "-u", "origin", "HEAD"]);

  let other = Machine::empty();
  other.ok(&["import", remote]);
  other.ok(&["hook", "add", "sync", "echo synced >> hook.log"]);
  other.ok(&["sync"]);
  assert!(!other.home("hook.log").exists(), "nothing was pulled");

  m.ok(&["sync"]);
  fs::write(m.repo(".tildr/encrypted.gpg"), "another bundle").unwrap();
  m.ok(&["sync"]);

  let sync = other.ok(&["sync"]);
  assert!(
    sync.contains("secrets changed on another machine"),
    "{sync}"
  );
  assert_eq!(read(other.home("hook.log")), "synced\n");
}

// --- backup ---

#[test]
fn backup_restore_keeps_the_replaced_repository() {
  let m = Machine::new();
  assert!(m.ok(&["backup", "list"]).contains("No backups"));
  m.write(".a", "first");
  m.ok(&["add", ".a"]);
  m.ok(&["backup"]);
  assert!(m.ok(&["backup", "list"]).contains(".dotfiles-backup-"));

  fs::write(m.home(".a"), "second").unwrap();
  m.write(".later", "later");
  m.ok(&["add", ".later"]);

  let inspect = m.home("inspect");
  m.ok(&["backup", "restore", "--to", inspect.to_str().unwrap()]);
  assert_eq!(read(inspect.join("common/.a")), "first");
  assert_eq!(read(m.home(".a")), "second");
  m.fails(&["backup", "restore", "--to", inspect.to_str().unwrap()]);

  m.fails(&["backup", "restore"]);
  assert_eq!(read(m.home(".a")), "second");

  m.ok(&["backup", "restore", "--force"]);
  assert_eq!(read(m.home(".a")), "first");
  assert!(!is_link(m.home(".later")));

  let kept: Vec<PathBuf> = fs::read_dir(m.home(""))
    .unwrap()
    .map(|entry| entry.unwrap().path())
    .filter(|path| path.to_string_lossy().contains(".dotfiles-"))
    .filter(|path| path.is_dir())
    .collect();
  assert_eq!(kept.len(), 1, "{kept:?}");
  assert_eq!(read(kept[0].join("common/.a")), "second");
  assert_eq!(read(kept[0].join("common/.later")), "later");
}

#[test]
fn backup_restore_rejects_other_archives() {
  let m = Machine::new();
  m.write("stuff/file", "x");
  let archive = m.home("other.tar.gz");
  let status = m
    .command("tar")
    .arg("-czf")
    .arg(&archive)
    .arg("stuff")
    .status()
    .unwrap();
  assert!(status.success());

  let message = m.fails(&["backup", "restore", archive.to_str().unwrap(), "--force"]);
  assert!(message.contains("not a backup"), "{message}");
  assert!(m.repo(".git").exists());
}

// --- doctor, config, git and JSON ---

#[test]
fn doctor_fix_repairs_links_and_keeps_user_files() {
  let m = Machine::new();
  for file in [".a", ".b"] {
    m.write(file, file);
  }
  m.ok(&["add", ".a", ".b"]);
  fs::remove_file(m.home(".a")).unwrap();
  m.fails(&["doctor"]);
  m.ok(&["doctor", "--fix"]);
  assert!(is_link(m.home(".a")));

  replace_link(&m, ".b", "mine");
  m.fails(&["doctor", "--fix"]);
  assert_eq!(read(m.home(".b")), "mine");

  let report = m.json(&["doctor", "--json"]);
  let links = report
    .as_array()
    .unwrap()
    .iter()
    .find(|check| check["name"] == "Symlinks")
    .unwrap();
  assert_eq!(links["status"], "fail");
  assert_eq!(links["issues"], 1);
}

#[test]
fn config_reads_and_validates_settings() {
  let m = Machine::empty();
  let path = m.ok(&["config", "path"]);
  assert!(path.trim().ends_with("tildr/config.toml"), "{path}");

  assert_eq!(m.ok(&["config", "get", "git.auto_commit"]), "true\n");
  m.ok(&["config", "set", "git.auto_commit", "false"]);
  assert_eq!(m.ok(&["config", "get", "git.auto_commit"]), "false\n");
  assert!(m.ok(&["config", "get"]).contains("core.repo = ~/.dotfiles"));

  m.fails(&["config", "set", "git.auto_commit", "maybe"]);
  m.fails(&["config", "set", "core.search_threshold", "-1"]);
  assert!(m.fails(&["config", "get", "nope"]).contains("core.repo"));
  assert_eq!(m.ok(&["config", "get", "git.auto_commit"]), "false\n");
}

#[test]
fn git_runs_in_the_repository_and_keeps_the_exit_code() {
  let m = Machine::new();
  m.write(".a", "a");
  m.ok(&["add", ".a"]);
  assert!(m.ok(&["git", "log", "--oneline"]).contains("add .a"));
  assert!(m.ok(&["git", "--", "ls-files"]).contains("common/.a"));

  let missing = m.run(&["git", "config", "--get", "no.such-key"]);
  assert_eq!(missing.status.code(), Some(1));
}

#[test]
fn json_output_is_parseable() {
  let m = Machine::new();
  assert_eq!(m.json(&["list", "--json"]), Value::Array(Vec::new()));
  m.write(".a.toml", "12345");
  m.ok(&["add", ".a.toml"]);

  let list = m.json(&["list", "--json"]);
  assert_eq!(list[0]["filepath"], "~/.a.toml");
  assert_eq!(list[0]["profile"], "common");
  assert_eq!(list[0]["size"], 5);

  let stats = m.json(&["stats", "--json"]);
  assert_eq!(stats["files"], 1);
  assert_eq!(stats["extensions"]["toml"], 1);

  assert_eq!(m.json(&["apply", "--check", "--json"])["checked"], 1);
  fs::remove_file(m.home(".a.toml")).unwrap();
  let check = m.json(&["apply", "--check", "--json"]);
  assert_eq!(check["issues"][0]["problem"], "missing");
  m.fails(&["apply", "--check", "--json"]);
}

// --- completion ---

#[test]
fn completion_offers_names_in_the_style_typed() {
  let m = Machine::new();
  for file in [".bashrc", ".config/app/x"] {
    m.write(file, file);
  }
  m.ok(&["add", ".bashrc", ".config/app/x"]);
  m.ok(&["profile", "create", "work"]);
  m.ok(&["group", "create", "shell", "--files", ".bashrc"]);

  assert_eq!(m.ok(&["__complete", "files", ".b"]), ".bashrc\n");
  assert_eq!(m.ok(&["__complete", "files", "~/.c"]), "~/.config/app/x\n");
  assert_eq!(m.ok(&["__complete", "profiles"]), "work\n");
  assert_eq!(m.ok(&["__complete", "groups", "s"]), "shell\n");
  // Nothing may be written to the command line of a new user.
  assert_eq!(Machine::empty().ok(&["__complete", "files", "-"]), "");
}

#[test]
fn bash_completion_uses_the_names() {
  let m = Machine::new();
  m.write(".bashrc", "x");
  m.ok(&["add", ".bashrc"]);
  fs::write(m.root.join("c.bash"), m.ok(&["completions", "bash"])).unwrap();

  let binary = Path::new(env!("CARGO_BIN_EXE_tildr"));
  let path = format!(
    "{}:{}",
    binary.parent().unwrap().display(),
    std::env::var("PATH").unwrap()
  );
  let complete = |words: &str, index: usize| {
    let script = format!(
      "source '{}'; COMP_WORDS=({words}); COMP_CWORD={index}; \
       _tildr_names tildr \"${{COMP_WORDS[COMP_CWORD]}}\" \"${{COMP_WORDS[COMP_CWORD-1]}}\"; \
       printf '%s\\n' \"${{COMPREPLY[@]}}\"",
      m.root.join("c.bash").display()
    );
    let output = m
      .command("bash")
      .env("PATH", &path)
      .args(["--norc", "-c", &script])
      .output();
    output.map(|output| text(&output)).ok()
  };

  let Some(files) = complete("tildr cat .b", 2) else {
    eprintln!("skipped: bash is not installed");
    return;
  };
  assert_eq!(files, ".bashrc\n");
  assert_eq!(complete("tildr cat --le", 2).unwrap(), "--less\n");
}

#[test]
fn git_status_accepts_git_options() {
  let machine = Machine::new();
  machine.write(".bashrc", "a\n");
  machine.ok(&["add", ".bashrc"]);
  fs::write(machine.repo("common/.bashrc"), "b\n").unwrap();

  assert_eq!(
    machine.ok(&["git", "status", "--short"]).trim(),
    "M common/.bashrc"
  );
}

#[test]
fn a_path_outside_home_is_refused_with_a_clear_message() {
  let machine = Machine::new();

  let error = machine.fails(&["add", "/etc/hosts"]);

  assert!(error.contains("outside your HOME directory"), "{error}");
}

#[test]
fn status_offers_both_versions_of_a_replaced_file() {
  let machine = Machine::new();
  machine.write(".bashrc", "a\n");
  machine.ok(&["add", ".bashrc"]);
  fs::remove_file(machine.home(".bashrc")).unwrap();
  machine.write(".bashrc", "b\n");

  let status = machine.fails(&["status"]);

  assert!(status.contains("tildr adopt <file>"), "{status}");
  assert!(status.contains("tildr apply --force"), "{status}");
}

#[test]
fn variables_of_a_git_hook_do_not_redirect_commits() {
  let machine = Machine::new();
  machine.write(".bashrc", "a\n");
  let other = machine.root.join("other");
  fs::create_dir(&other).unwrap();

  let output = machine
    .command(env!("CARGO_BIN_EXE_tildr"))
    .args(["add", ".bashrc"])
    .env("GIT_DIR", &other)
    .env("GIT_INDEX_FILE", other.join("index"))
    .output()
    .unwrap();

  assert!(output.status.success(), "{}", text(&output));
  assert!(machine.git(&["ls-files"]).contains("common/.bashrc"));
  assert!(!other.join("index").exists());
}
