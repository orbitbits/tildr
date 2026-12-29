use anyhow::{Context, Result};
use std::{
  fs,
  path::{Path, PathBuf},
  sync::atomic::{AtomicU64, Ordering},
};
use tildr_fs::{symlink::is_symlink, utils::write_atomic_with_mode};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BundleState {
  Current,
  /// A registered file changed after the bundle was written.
  Stale,
  /// These registered files are not in HOME, so the bundle cannot be rebuilt
  /// without losing them.
  Incomplete(Vec<String>),
}

/// One registered file, compared with the bundle.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EntryState {
  Current,
  /// HOME has another version.
  Changed,
  /// Not in HOME.
  Missing,
  /// The bundle does not hold its content.
  NotEncrypted,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Change {
  New,
  Unchanged,
  /// HOME has different content.
  Conflict,
}

struct DecryptedFile {
  relative: PathBuf,
  staged: PathBuf,
  change: Change,
}

/// Decrypted secrets waiting in a private directory, removed on drop.
pub struct DecryptedBundle {
  files: Vec<DecryptedFile>,
  link_only: Vec<PathBuf>,
  missing: Vec<PathBuf>,
  _staging: StagingDir,
}

impl DecryptedBundle {
  pub(crate) fn read(staging: StagingDir, entries: &[String], home_path: &Path) -> Result<Self> {
    let root = staging.path().canonicalize()?;
    let mut bundle = Self {
      files: Vec::new(),
      link_only: Vec::new(),
      missing: Vec::new(),
      _staging: staging,
    };

    // Only registered paths are considered, whatever else the archive carries.
    for entry in entries {
      bundle.collect(&root, Path::new(entry), home_path)?;
    }
    Ok(bundle)
  }

  fn collect(&mut self, root: &Path, relative: &Path, home_path: &Path) -> Result<()> {
    let staged = root.join(relative);
    let Ok(metadata) = staged.symlink_metadata() else {
      self.missing.push(relative.to_path_buf());
      return Ok(());
    };

    // A symlink, or a path that leaves the staging directory through one.
    if metadata.is_symlink() || staged.canonicalize()? != staged {
      self.link_only.push(relative.to_path_buf());
      return Ok(());
    }

    if metadata.is_dir() {
      for entry in fs::read_dir(&staged)? {
        self.collect(root, &relative.join(entry?.file_name()), home_path)?;
      }
      return Ok(());
    }

    let destination = home_path.join(relative);
    let change = if !destination.exists() {
      Change::New
    } else if fs::read(&destination)
      .is_ok_and(|current| fs::read(&staged).is_ok_and(|decrypted| decrypted == current))
    {
      Change::Unchanged
    } else {
      Change::Conflict
    };

    self.files.push(DecryptedFile {
      relative: relative.to_path_buf(),
      staged,
      change,
    });
    Ok(())
  }

  /// State of a registered entry, which may be a directory.
  pub fn entry_state(&self, entry: &str) -> EntryState {
    let lost = self
      .missing
      .iter()
      .chain(&self.link_only)
      .any(|path| path.starts_with(entry));
    let has = |change: Change| {
      self
        .files
        .iter()
        .any(|file| file.change == change && file.relative.starts_with(entry))
    };

    if lost {
      EntryState::NotEncrypted
    } else if has(Change::Conflict) {
      EntryState::Changed
    } else if has(Change::New) {
      EntryState::Missing
    } else {
      EntryState::Current
    }
  }

  /// Files whose content in HOME differs from the bundle.
  pub fn conflicts(&self) -> Vec<&Path> {
    self
      .files
      .iter()
      .filter(|file| file.change == Change::Conflict)
      .map(|file| file.relative.as_path())
      .collect()
  }

  /// Entries stored as a symlink by Tildr 0.3.3 or older: their content is not
  /// in the bundle.
  pub fn link_only(&self) -> &[PathBuf] {
    &self.link_only
  }

  /// Registered entries that the bundle does not contain.
  pub fn missing(&self) -> &[PathBuf] {
    &self.missing
  }

  /// Write the new files to HOME, and the conflicting ones when `overwrite` is
  /// set. Returns how many files were written.
  pub fn install(&self, home_path: &Path, overwrite: bool) -> Result<usize> {
    let mut written = 0;

    for file in &self.files {
      let wanted = match file.change {
        Change::New => true,
        Change::Conflict => overwrite,
        Change::Unchanged => false,
      };
      if wanted {
        install_file(&file.staged, &home_path.join(&file.relative))
          .with_context(|| format!("failed to restore {}", file.relative.display()))?;
        written += 1;
      }
    }
    Ok(written)
  }
}

fn install_file(staged: &Path, destination: &Path) -> Result<()> {
  if is_symlink(destination) && !destination.exists() {
    fs::remove_file(destination)?;
  }
  if let Some(parent) = destination.parent() {
    create_private_dir_all(parent)?;
  }

  let metadata = fs::metadata(staged)?;
  write_atomic_with_mode(destination, fs::read(staged)?, owner_mode(&metadata))?;

  // Keep the original time, or the file would look newer than its bundle.
  fs::File::options()
    .write(true)
    .open(destination)?
    .set_modified(metadata.modified()?)?;
  Ok(())
}

#[cfg(unix)]
fn owner_mode(metadata: &fs::Metadata) -> u32 {
  use std::os::unix::fs::PermissionsExt;
  // The owner can always write, so the modification time can be restored.
  (metadata.permissions().mode() & 0o700) | 0o600
}

#[cfg(not(unix))]
fn owner_mode(_metadata: &fs::Metadata) -> u32 {
  0o600
}

fn create_private_dir_all(path: &Path) -> std::io::Result<()> {
  let mut builder = fs::DirBuilder::new();
  builder.recursive(true);
  #[cfg(unix)]
  {
    use std::os::unix::fs::DirBuilderExt;
    builder.mode(0o700);
  }
  builder.create(path)
}

/// Private temporary directory, removed on drop.
pub(crate) struct StagingDir(PathBuf);

impl StagingDir {
  pub(crate) fn new() -> Result<Self> {
    static NEXT_ID: AtomicU64 = AtomicU64::new(0);

    let nanos = std::time::SystemTime::now()
      .duration_since(std::time::UNIX_EPOCH)?
      .as_nanos();
    let path = std::env::temp_dir().join(format!(
      "tildr-secrets-{}-{nanos}-{}",
      std::process::id(),
      NEXT_ID.fetch_add(1, Ordering::Relaxed)
    ));

    let mut builder = fs::DirBuilder::new();
    #[cfg(unix)]
    {
      use std::os::unix::fs::DirBuilderExt;
      builder.mode(0o700);
    }
    // Not recursive: fails if someone else already created the path.
    builder
      .create(&path)
      .context("failed to create a temporary directory")?;
    Ok(Self(path))
  }

  pub(crate) fn path(&self) -> &Path {
    &self.0
  }
}

impl Drop for StagingDir {
  fn drop(&mut self) {
    let _ = fs::remove_dir_all(&self.0);
  }
}
