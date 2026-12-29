use anyhow::{Context, Result, bail};
use std::{
  fs, io,
  path::{Component, Path, PathBuf},
  process::{Command, Stdio},
  time::SystemTime,
};

use tildr_fs::{
  symlink::is_symlink,
  utils::{staging_path, write_atomic},
};
use tildr_utils::fs::{ensure_local_files_ignored, tildr_dir};

use crate::bundle::{BundleState, DecryptedBundle, EntryState, StagingDir};

/// Bundles without a format stored the symlink of a managed file instead of its
/// content. Format 2 always stores the content.
const BUNDLE_FORMAT: u32 = 2;

/// Who can open the bundle.
#[derive(Debug, Clone, Copy)]
pub enum Recipient<'a> {
  /// Anyone with the passphrase.
  Passphrase,
  /// The owner of this GPG key.
  Key(&'a str),
}

pub struct GpgIntegration {
  repo_path: PathBuf,
  pub(crate) gnupg_home: Option<PathBuf>,
}

impl GpgIntegration {
  pub fn new(repo_path: &Path) -> Self {
    Self {
      repo_path: repo_path.to_path_buf(),
      gnupg_home: None,
    }
  }

  pub fn bundle_path(&self) -> PathBuf {
    tildr_dir(&self.repo_path).join("encrypted.gpg")
  }

  /// List available secret keys as (key_id, uid) pairs
  pub fn list_secret_keys(&self) -> Result<Vec<(String, String)>> {
    let output = self
      .gpg()
      .args([
        "--list-secret-keys",
        "--keyid-format",
        "LONG",
        "--with-colons",
      ])
      .output()?;

    if !output.status.success() {
      bail!(
        "gpg --list-secret-keys failed: {}",
        String::from_utf8_lossy(&output.stderr)
      );
    }

    let stdout = String::from_utf8_lossy(&output.stdout);
    let mut keys: Vec<(String, String)> = Vec::new();
    let mut current_key_id = String::new();
    let mut uid_collected = false;

    for line in stdout.lines() {
      let parts: Vec<&str> = line.split(':').collect();
      let record_type = parts.first().copied().unwrap_or("");

      // Match "sec" and "sec#" (offline primary key) but NOT "ssb" (subkeys)
      if record_type == "sec" || record_type == "sec#" {
        current_key_id = parts.get(4).unwrap_or(&"").to_string();
        uid_collected = false;
        continue;
      }

      if record_type == "uid" && !current_key_id.is_empty() && !uid_collected {
        let uid = parts.get(9).unwrap_or(&"").to_string();
        if !uid.is_empty() {
          keys.push((current_key_id.clone(), uid));
          uid_collected = true;
        }
      }
    }

    // Deduplicate by key_id — same key appearing twice (e.g. in multiple keyrings)
    let mut seen = std::collections::HashSet::new();
    keys.retain(|(key_id, _)| seen.insert(key_id.clone()));

    Ok(keys)
  }

  /// Encrypt the contents of `entries` into the bundle.
  ///
  /// The archive is piped to gpg, so plaintext never touches the repository, and
  /// the current bundle is only replaced by a complete one.
  pub fn encrypt(
    &self,
    entries: &[String],
    home_path: &Path,
    recipient: Recipient<'_>,
  ) -> Result<()> {
    if matches!(recipient, Recipient::Key("")) {
      bail!("No GPG key configured for asymmetric encryption. Set [crypto].gpg_key in config.toml");
    }
    validate_entries(entries)?;
    if let Some(entry) = entries.iter().find(|entry| !home_path.join(entry).exists()) {
      bail!(
        "File not found in HOME: {entry}. Run `tildr secret decrypt` first, or drop it with `tildr secret rm`."
      );
    }

    ensure_local_files_ignored(&self.repo_path)?;
    self.remove_plaintext_leftovers()?;

    let bundle = self.bundle_path();
    let staging = staging_path(&bundle);
    let written = self
      .write_bundle(entries, home_path, recipient, &staging)
      .and_then(|()| Ok(fs::rename(&staging, &bundle)?));
    if written.is_err() {
      let _ = fs::remove_file(&staging);
    }
    written?;

    write_atomic(&self.format_path(), format!("{BUNDLE_FORMAT}\n"))
  }

  fn write_bundle(
    &self,
    entries: &[String],
    home_path: &Path,
    recipient: Recipient<'_>,
    output: &Path,
  ) -> Result<()> {
    // `-h` archives the content behind a symlink: managed files are symlinks.
    let mut tar = Command::new("tar")
      .args(["-chf", "-", "-C"])
      .arg(home_path)
      .arg("--")
      .args(entries)
      .stdout(Stdio::piped())
      .spawn()
      .context("failed to run tar")?;
    let archive = tar.stdout.take().context("failed to read from tar")?;

    let mut gpg = self.gpg();
    gpg.args(["--batch", "--yes"]);
    match recipient {
      Recipient::Passphrase => gpg.args(["--symmetric", "--cipher-algo", "AES256"]),
      Recipient::Key(key) => gpg.args(["--recipient", key, "--encrypt"]),
    };
    let gpg_status = gpg.arg("--output").arg(output).stdin(archive).status();
    // Close our copy of the pipe, or tar would wait forever if gpg stopped early.
    drop(gpg);
    let tar_status = tar.wait()?;

    if !gpg_status.context("failed to run gpg")?.success() {
      match recipient {
        Recipient::Passphrase => bail!("gpg symmetric encryption failed"),
        Recipient::Key(key) => bail!("gpg asymmetric encryption failed for recipient: {key}"),
      }
    }
    if !tar_status.success() {
      bail!("tar failed while reading the files to encrypt");
    }
    Ok(())
  }

  /// Decrypt the bundle into a private temporary directory and compare it with
  /// HOME. Nothing is written to HOME until [`DecryptedBundle::install`].
  pub fn decrypt(&self, entries: &[String], home_path: &Path) -> Result<DecryptedBundle> {
    validate_entries(entries)?;
    let bundle = self.bundle_path();
    if !bundle.exists() {
      bail!("No encrypted bundle found: {}", bundle.display());
    }

    let staging = StagingDir::new()?;
    let mut gpg = self
      .gpg()
      .args(["--batch", "--yes", "--decrypt"])
      .arg(&bundle)
      .stdout(Stdio::piped())
      .spawn()
      .context("failed to run gpg")?;
    let archive = gpg.stdout.take().context("failed to read from gpg")?;

    let mut tar = Command::new("tar");
    tar.args(["-xf", "-", "-C"]).arg(staging.path());
    let tar_status = tar.stdin(archive).status();
    drop(tar);

    if !gpg.wait()?.success() {
      bail!("gpg decryption failed");
    }
    if !tar_status.context("failed to run tar")?.success() {
      bail!("tar extraction failed");
    }

    DecryptedBundle::read(staging, entries, home_path)
  }

  /// Whether the bundle reflects the registered files in HOME.
  pub fn bundle_state(&self, entries: &[String], home_path: &Path) -> Result<BundleState> {
    let states = self.entry_states(entries, home_path)?;
    let missing: Vec<String> = states
      .iter()
      .filter(|(_, state)| *state == EntryState::Missing)
      .map(|(entry, _)| entry.clone())
      .collect();

    Ok(if !missing.is_empty() {
      BundleState::Incomplete(missing)
    } else if states
      .iter()
      .all(|(_, state)| *state == EntryState::Current)
    {
      BundleState::Current
    } else {
      BundleState::Stale
    })
  }

  /// State of each registered file, from dates and without decrypting.
  pub fn entry_states(
    &self,
    entries: &[String],
    home_path: &Path,
  ) -> Result<Vec<(String, EntryState)>> {
    let encrypted_at = match fs::metadata(self.bundle_path()) {
      Ok(bundle) => Some(bundle.modified()?),
      Err(_) => None,
    };
    let current_format = self.has_current_format();

    let mut states = Vec::with_capacity(entries.len());
    for entry in entries {
      let path = home_path.join(entry);
      let state = if !path.exists() {
        EntryState::Missing
      } else if let Some(encrypted_at) = encrypted_at
        && (current_format || !is_symlink(&path))
      {
        if modified_after(&path, encrypted_at)? {
          EntryState::Changed
        } else {
          EntryState::Current
        }
      } else {
        EntryState::NotEncrypted
      };
      states.push((entry.clone(), state));
    }
    Ok(states)
  }

  /// Force the next sync to rebuild the bundle.
  pub fn mark_stale(&self) -> Result<()> {
    match fs::remove_file(self.format_path()) {
      Err(err) if err.kind() != io::ErrorKind::NotFound => Err(err.into()),
      _ => Ok(()),
    }
  }

  /// Plaintext archives left in the repository by an interrupted run of
  /// Tildr 0.3.3 or older.
  pub fn plaintext_leftovers(&self) -> Vec<PathBuf> {
    ["encrypt.tar", "decrypt.tar"]
      .iter()
      .map(|name| tildr_dir(&self.repo_path).join(name))
      .filter(|path| path.exists())
      .collect()
  }

  fn remove_plaintext_leftovers(&self) -> Result<()> {
    for path in self.plaintext_leftovers() {
      fs::remove_file(path)?;
    }
    Ok(())
  }

  /// Files of `.tildr/` that belong to the encrypted bundle, relative to the repository.
  pub fn tracked_files() -> [&'static str; 3] {
    [
      ".tildr/encrypted.gpg",
      ".tildr/encrypted-items",
      ".tildr/encrypted-format",
    ]
  }

  fn format_path(&self) -> PathBuf {
    tildr_dir(&self.repo_path).join("encrypted-format")
  }

  fn has_current_format(&self) -> bool {
    fs::read_to_string(self.format_path())
      .ok()
      .and_then(|format| format.trim().parse::<u32>().ok())
      .is_some_and(|format| format >= BUNDLE_FORMAT)
  }

  fn gpg(&self) -> Command {
    let mut command = Command::new("gpg");
    if let Some(home) = &self.gnupg_home {
      command.env("GNUPGHOME", home);
    }
    // gpg finds the terminal for the passphrase prompt through its stdin, which
    // is the archive when encrypting.
    if std::env::var_os("GPG_TTY").is_none()
      && let Some(tty) = current_tty()
    {
      command.env("GPG_TTY", tty);
    }
    command
  }
}

fn current_tty() -> Option<String> {
  let output = Command::new("tty").stdin(Stdio::inherit()).output().ok()?;
  let name = String::from_utf8(output.stdout).ok()?;
  output.status.success().then(|| name.trim().to_string())
}

fn modified_after(path: &Path, instant: SystemTime) -> Result<bool> {
  let metadata = fs::metadata(path)?;
  if !metadata.is_dir() {
    return Ok(metadata.modified()? > instant);
  }

  for entry in fs::read_dir(path)? {
    if modified_after(&entry?.path(), instant)? {
      return Ok(true);
    }
  }
  Ok(false)
}

fn validate_entries(entries: &[String]) -> Result<()> {
  if entries.is_empty() {
    bail!("No files listed in .tildr/encrypted-items");
  }

  for entry in entries {
    let relative = !entry.is_empty()
      && Path::new(entry)
        .components()
        .all(|component| matches!(component, Component::Normal(_)));
    if !relative {
      bail!("Invalid HOME-relative path in encrypted-items: {entry}");
    }
  }
  Ok(())
}
