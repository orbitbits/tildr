use anyhow::Result;
use std::{
  collections::hash_map::DefaultHasher,
  fs,
  hash::{Hash, Hasher},
  io,
  path::{Path, PathBuf},
};

use tildr_fs::utils::{staging_path, write_atomic};

#[cfg(target_os = "linux")]
use std::process::{Command, Stdio};

// IMPORTANT: These files are not considered user files, so they will be
// ignored by default.
//
// Internal Tildr directory name
const TILDR_DIR: &str = ".tildr";

// List of ignored files in all repository Tildr
const IGNORE_FILES: &[&str] = &[
  ".DS_Store",
  "Thumbs.db",
  ".gitkeep",
  ".gitignore",
  ".tildrignore",
];
//
// List of ignored extensions in all repository Tildr
const IGNORE_EXTENSION: &[&str] = &["tmp", "swp"];
//
// List of ignored suffixes in all repository Tildr
const IGNORE_SUFFIXES: &[&str] = &["~"];

/// Returns the path to the `.tildr/` internal directory.
/// Creates the directory if it does not exist.
pub fn tildr_dir(repo_path: &Path) -> PathBuf {
  let dir = repo_path.join(TILDR_DIR);
  let _ = std::fs::create_dir_all(&dir);
  dir
}

/// Files under `.tildr/` that belong to this machine and must never be committed.
const LOCAL_FILES: &[&str] = &[".gitignore", "local.json", "*.tar", "*.tmp"];

/// Keep machine-local files of `.tildr/` out of Git. The ignore file lists
/// itself, so creating it does not dirty the repository.
pub fn ensure_local_files_ignored(repo_path: &Path) -> Result<()> {
  let path = tildr_dir(repo_path).join(".gitignore");
  let mut content = match fs::read_to_string(&path) {
    Ok(content) => content,
    Err(err) if err.kind() == io::ErrorKind::NotFound => String::new(),
    Err(err) => return Err(err.into()),
  };

  let missing: Vec<&str> = LOCAL_FILES
    .iter()
    .copied()
    .filter(|pattern| !content.lines().any(|line| line.trim() == *pattern))
    .collect();
  if missing.is_empty() {
    return Ok(());
  }

  if !content.is_empty() && !content.ends_with('\n') {
    content.push('\n');
  }
  for pattern in missing {
    content.push_str(pattern);
    content.push('\n');
  }
  write_atomic(&path, content)
}

pub fn should_ignore(path: &Path) -> bool {
  if let Some(name) = path.file_name().and_then(|n| n.to_str())
    && name == TILDR_DIR
  {
    return true;
  }

  let file_name = match path.file_name().and_then(|n| n.to_str()) {
    Some(n) => n,
    None => return false,
  };

  // Nome exato
  if IGNORE_FILES.contains(&file_name) {
    return true;
  }

  // macOS AppleDouble resource fork metadata, e.g. `._.bashrc`.
  if file_name.starts_with("._") {
    return true;
  }

  // Sufixo tipo *~
  if IGNORE_SUFFIXES.iter().any(|s| file_name.ends_with(s)) {
    return true;
  }

  // Extensão
  if let Some(ext) = path.extension().and_then(|e| e.to_str())
    && IGNORE_EXTENSION.contains(&ext.to_ascii_lowercase().as_str())
  {
    return true;
  }

  false
}

pub fn format_size(size: u64) -> String {
  const KB: u64 = 1024;
  const MB: u64 = KB * 1024;

  if size >= MB {
    format!("{:.1} MB", size as f64 / MB as f64)
  } else if size >= KB {
    format!("{:.1} KB", size as f64 / KB as f64)
  } else {
    format!("{size} B")
  }
}

pub fn short_id(path: &str) -> String {
  let mut hasher = DefaultHasher::new();
  path.hash(&mut hasher);
  format!("{:x}", hasher.finish())[0..4].to_string()
}

/// Move a file, replacing `dst`, also across filesystems.
pub fn move_file(src: &Path, dst: &Path) -> io::Result<()> {
  match fs::rename(src, dst) {
    Ok(_) => Ok(()),
    Err(e) if e.kind() == io::ErrorKind::CrossesDevices => {
      // Stage beside the destination so it is only replaced by a complete copy.
      let staging = staging_path(dst);
      let moved = fs::copy(src, &staging).and_then(|_| fs::rename(&staging, dst));
      if let Err(err) = moved {
        let _ = fs::remove_file(&staging);
        return Err(err);
      }
      fs::remove_file(src)
    }
    Err(e) => Err(e),
  }
}

pub fn move_dir(src: &Path, dst: &Path) -> io::Result<()> {
  copy_dir_all(src, dst)?;
  fs::remove_dir_all(src)?;
  Ok(())
}

pub fn move_to_trash(path: &Path) -> Result<()> {
  #[cfg(target_os = "linux")]
  if gio_trash(path).is_ok() {
    return Ok(());
  }

  trash::delete(path)?;
  Ok(())
}

#[cfg(target_os = "linux")]
fn gio_trash(path: &Path) -> Result<()> {
  let mut cmd = Command::new("gio");
  cmd.arg("trash").arg(path);

  if !cfg!(debug_assertions) {
    cmd.stdout(Stdio::null());
    cmd.stderr(Stdio::null());
  }

  let status = cmd.status()?;

  if !status.success() {
    anyhow::bail!("Failed to move to trash using gio");
  }

  Ok(())
}

fn copy_dir_all(src: &Path, dst: &Path) -> io::Result<()> {
  fs::create_dir_all(dst)?;

  for entry in fs::read_dir(src)? {
    let entry = entry?;
    let file_type = entry.file_type()?;
    let dest_path = dst.join(entry.file_name());

    if file_type.is_dir() {
      copy_dir_all(&entry.path(), &dest_path)?;
    } else {
      fs::copy(entry.path(), &dest_path)?;
    }
  }

  Ok(())
}

pub fn ensure_parent(path: &Path) -> io::Result<()> {
  if let Some(parent) = path.parent() {
    fs::create_dir_all(parent)?;
  }
  Ok(())
}

pub fn remove_path(path: &Path) -> io::Result<()> {
  if path.is_dir() {
    fs::remove_dir_all(path)
  } else {
    fs::remove_file(path)
  }
}
