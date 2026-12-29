//! Keeps the plaintext sources of registered secrets out of Git.

use anyhow::Result;
use std::{
  fs, io,
  path::{Path, PathBuf},
};
use tildr_crypto::EncryptManifest;
use tildr_fs::utils::write_atomic;

/// Add every stored variant of the registered secrets to `.gitignore`. A secret
/// can reach a new storage path when it is moved or copied between profiles.
pub fn ignore_secret_sources(repo_path: &Path) -> Result<()> {
  let manifest = EncryptManifest::new(repo_path);
  let mut lines = Vec::new();

  for entry in manifest.entries()? {
    for root in storage_roots(repo_path) {
      let source = root.join(&entry);
      if source.symlink_metadata().is_ok()
        && let Ok(relative) = source.strip_prefix(repo_path)
      {
        lines.push(relative.display().to_string());
      }
    }
  }
  add_to_gitignore(repo_path, &lines)
}

pub fn add_to_gitignore(repo_path: &Path, lines: &[String]) -> Result<()> {
  let gitignore = repo_path.join(".gitignore");
  let mut content = match fs::read_to_string(&gitignore) {
    Ok(content) => content,
    Err(err) if err.kind() == io::ErrorKind::NotFound => String::new(),
    Err(err) => return Err(err.into()),
  };

  let mut changed = false;
  for line in lines {
    // An anchored entry covers the same path as the plain one.
    if content
      .lines()
      .any(|existing| existing.trim().trim_start_matches('/') == line)
    {
      continue;
    }
    if !content.is_empty() && !content.ends_with('\n') {
      content.push('\n');
    }
    content.push_str(line);
    content.push('\n');
    changed = true;
  }

  if changed {
    write_atomic(&gitignore, content)?;
  }
  Ok(())
}

fn storage_roots(repo_path: &Path) -> Vec<PathBuf> {
  let mut roots = vec![repo_path.to_path_buf(), repo_path.join("common")];
  if let Ok(profiles) = fs::read_dir(repo_path.join("profiles")) {
    roots.extend(profiles.filter_map(|entry| entry.ok().map(|entry| entry.path())));
  }
  roots
}
