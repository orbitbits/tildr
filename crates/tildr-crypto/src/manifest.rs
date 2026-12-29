use anyhow::Result;
use std::{
  fs,
  path::{Path, PathBuf},
};

use tildr_fs::utils::write_atomic;
use tildr_utils::fs::tildr_dir;

pub struct EncryptManifest {
  pub(crate) path: PathBuf,
}

impl EncryptManifest {
  pub fn new(repo_path: &Path) -> Self {
    Self {
      path: tildr_dir(repo_path).join("encrypted-items"),
    }
  }

  pub fn exists(&self) -> bool {
    self.path.exists()
  }

  pub fn entries(&self) -> Result<Vec<String>> {
    if !self.path.exists() {
      return Ok(vec![]);
    }
    let content = fs::read_to_string(&self.path)?;
    Ok(
      content
        .lines()
        .map(|l| l.trim().to_string())
        .filter(|l| !l.is_empty())
        .collect(),
    )
  }

  pub fn add(&self, entry: &str) -> Result<()> {
    let mut entries = self.entries()?;
    let entry = entry.trim().to_string();
    if !entries.contains(&entry) {
      entries.push(entry);
      self.write(&entries)?;
    }
    Ok(())
  }

  /// Follow a renamed file. Returns whether the entry existed.
  pub fn rename(&self, from: &str, to: &str) -> Result<bool> {
    let mut entries = self.entries()?;
    let Some(entry) = entries.iter_mut().find(|entry| *entry == from) else {
      return Ok(false);
    };
    *entry = to.to_string();
    self.write(&entries)?;
    Ok(true)
  }

  pub fn remove(&self, entry: &str) -> Result<bool> {
    let mut entries = self.entries()?;
    let before = entries.len();
    entries.retain(|e| e != entry.trim());
    if entries.len() < before {
      self.write(&entries)?;
      return Ok(true);
    }
    Ok(false)
  }

  fn write(&self, entries: &[String]) -> Result<()> {
    write_atomic(&self.path, entries.join("\n") + "\n")
  }
}
