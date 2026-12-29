use anyhow::{Context, Result};
use std::{
  ffi::OsString,
  fs::{self, OpenOptions},
  io::Write,
  path::{Path, PathBuf},
  sync::atomic::{AtomicU64, Ordering},
};

pub fn backup_path(path: &Path) -> PathBuf {
  let name = path
    .file_name()
    .map(|n| format!("{}.bak", n.to_string_lossy()))
    .unwrap_or_else(|| "backup.bak".to_string());
  path.with_file_name(name)
}

/*
Backups can cause a lot of problems with the accumulation of .bak files.
For better user adaptation, we will investigate further to add this feature in future versions.
*/

// pub fn backup_file(path: &Path) -> Result<PathBuf> {
//   let backup = backup_path(path);
//   if path.is_file() {
//     fs::copy(path, &backup)?;
//   }
//   Ok(backup)
// }

/// Unused sibling name for staging a file next to its destination. The `.tmp`
/// extension keeps it out of repository scans.
pub fn staging_path(path: &Path) -> PathBuf {
  static NEXT_ID: AtomicU64 = AtomicU64::new(0);

  let mut name = OsString::from(".");
  name.push(path.file_name().unwrap_or_default());
  name.push(format!(
    ".{}-{}.tmp",
    std::process::id(),
    NEXT_ID.fetch_add(1, Ordering::Relaxed)
  ));
  path.with_file_name(name)
}

/// Replace the contents of `path` in one step, so an interrupted write never
/// leaves a truncated file. A symlink is written through, not replaced, and the
/// permissions of an existing file are kept.
pub fn write_atomic(path: &Path, contents: impl AsRef<[u8]>) -> Result<()> {
  replace_contents(path, contents.as_ref(), None)
}

/// Like [`write_atomic`], with explicit permissions that also apply while the
/// file is being written.
pub fn write_atomic_with_mode(path: &Path, contents: impl AsRef<[u8]>, mode: u32) -> Result<()> {
  replace_contents(path, contents.as_ref(), Some(mode))
}

fn replace_contents(path: &Path, contents: &[u8], mode: Option<u32>) -> Result<()> {
  let destination = path.canonicalize().unwrap_or_else(|_| path.to_path_buf());
  let staging = staging_path(&destination);

  let written = write_staging(&staging, &destination, contents, mode)
    .and_then(|()| fs::rename(&staging, &destination));
  if written.is_err() {
    let _ = fs::remove_file(&staging);
  }

  written.with_context(|| format!("failed to write {}", path.display()))
}

fn write_staging(
  staging: &Path,
  destination: &Path,
  contents: &[u8],
  mode: Option<u32>,
) -> std::io::Result<()> {
  let mut options = OpenOptions::new();
  options.write(true).create_new(true);

  #[cfg(unix)]
  if let Some(mode) = mode {
    use std::os::unix::fs::OpenOptionsExt;
    options.mode(mode);
  }
  #[cfg(not(unix))]
  let _ = mode;

  let mut file = options.open(staging)?;
  if mode.is_none()
    && let Ok(metadata) = fs::metadata(destination)
  {
    file.set_permissions(metadata.permissions())?;
  }
  file.write_all(contents)?;
  file.sync_all()
}

pub fn remove_file_or_dir(path: &Path) -> Result<()> {
  let meta = path.symlink_metadata()?;
  if meta.file_type().is_symlink() || meta.file_type().is_file() {
    fs::remove_file(path)?;
  } else if meta.file_type().is_dir() {
    fs::remove_dir_all(path)?;
  }
  Ok(())
}
