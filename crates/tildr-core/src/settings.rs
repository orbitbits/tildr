//! Access to the settings of `config.toml` by name.

use anyhow::{Context, Result, bail};

use crate::config::{Config, CryptoMode};

/// Every setting that `tildr config` can read and change.
pub const KEYS: &[&str] = &[
  "core.repo",
  "core.search_threshold",
  "core.color",
  "core.file_manager",
  "git.available",
  "git.enable",
  "git.auto_commit",
  "git.sync_remote",
  "git.sync_branch",
  "crypto.mode",
  "crypto.gpg_key",
];

impl Config {
  pub fn get(&self, key: &str) -> Result<String> {
    Ok(match key {
      "core.repo" => self.core.repo.clone(),
      "core.search_threshold" => self.core.search_threshold.to_string(),
      "core.color" => self.core.color.to_string(),
      "core.file_manager" => self.core.file_manager.clone(),
      "git.available" => self.git.available.to_string(),
      "git.enable" => self
        .git
        .enable
        .map(|enable| enable.to_string())
        .unwrap_or_default(),
      "git.auto_commit" => self.git.auto_commit.to_string(),
      "git.sync_remote" => self.git.sync_remote.clone(),
      "git.sync_branch" => self.git.sync_branch.clone(),
      "crypto.mode" => self.crypto.mode.to_string(),
      "crypto.gpg_key" => self.crypto.gpg_key.clone(),
      _ => return unknown(key),
    })
  }

  pub fn set(&mut self, key: &str, value: &str) -> Result<()> {
    let value = value.trim();
    match key {
      "core.repo" if value.is_empty() => bail!("core.repo cannot be empty"),
      "core.repo" => self.core.repo = value.to_string(),
      "core.search_threshold" => {
        self.core.search_threshold = value
          .parse()
          .with_context(|| format!("{key} expects a number, not '{value}'"))?;
      }
      "core.color" => self.core.color = boolean(key, value)?,
      "core.file_manager" => self.core.file_manager = value.to_string(),
      "git.available" => self.git.available = boolean(key, value)?,
      "git.enable" if value.is_empty() => self.git.enable = None,
      "git.enable" => self.git.enable = Some(boolean(key, value)?),
      "git.auto_commit" => self.git.auto_commit = boolean(key, value)?,
      "git.sync_remote" => self.git.sync_remote = value.to_string(),
      "git.sync_branch" => self.git.sync_branch = value.to_string(),
      "crypto.mode" => {
        self.crypto.mode = match value {
          "symmetric" => CryptoMode::Symmetric,
          "asymmetric" => CryptoMode::Asymmetric,
          _ => bail!("{key} expects symmetric or asymmetric, not '{value}'"),
        }
      }
      "crypto.gpg_key" => self.crypto.gpg_key = value.to_string(),
      _ => return unknown(key),
    }
    Ok(())
  }
}

fn boolean(key: &str, value: &str) -> Result<bool> {
  match value {
    "true" => Ok(true),
    "false" => Ok(false),
    _ => bail!("{key} expects true or false, not '{value}'"),
  }
}

fn unknown<T>(key: &str) -> Result<T> {
  bail!(
    "Unknown setting '{key}'. Settings:\n  {}",
    KEYS.join("\n  ")
  )
}
