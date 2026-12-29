use anyhow::{Context, Result};
use std::fs;
use std::path::{Path, PathBuf};
use tildr_fs::utils::write_atomic;

pub fn path(repo_path: &Path) -> PathBuf {
  repo_path.join(".tildrignore")
}

pub fn append(repo_path: &Path, pattern: &str) -> Result<()> {
  let ignore_file = path(repo_path);
  let pattern = pattern.trim();

  if pattern.is_empty() {
    anyhow::bail!("Pattern cannot be empty");
  }

  let mut content = if ignore_file.exists() {
    fs::read_to_string(&ignore_file).context("Failed to read .tildrignore")?
  } else {
    String::new()
  };

  if content.lines().any(|l| l.trim() == pattern) {
    return Ok(());
  }

  if !content.ends_with('\n') && !content.is_empty() {
    content.push('\n');
  }
  content.push_str(pattern);
  content.push('\n');

  write_atomic(&ignore_file, content)
}

/// Ignore exactly one HOME path, and not every file with the same name.
pub fn append_path(repo_path: &Path, relative: &Path) -> Result<()> {
  let mut pattern = String::from("/");
  for ch in relative.display().to_string().chars() {
    if matches!(ch, '\\' | '*' | '?' | '[' | ']' | '{' | '}') {
      pattern.push('\\');
    }
    pattern.push(ch);
  }
  append(repo_path, &pattern)
}

pub fn remove(repo_path: &Path, pattern: &str) -> Result<()> {
  let ignore_file = path(repo_path);

  if !ignore_file.exists() {
    anyhow::bail!(".tildrignore does not exist");
  }

  let content = fs::read_to_string(&ignore_file).context("Failed to read .tildrignore")?;
  let pattern = pattern.trim();

  if !content.lines().any(|line| line.trim() == pattern) {
    anyhow::bail!("Pattern '{}' not found in .tildrignore", pattern);
  }

  let new_content: String = content
    .lines()
    .filter(|l| l.trim() != pattern)
    .collect::<Vec<_>>()
    .join("\n");

  let final_content = if new_content.is_empty() {
    String::new()
  } else {
    format!("{}\n", new_content)
  };

  write_atomic(&ignore_file, final_content)
}

pub fn list(repo_path: &Path) -> Result<Vec<String>> {
  let ignore_file = path(repo_path);

  if !ignore_file.exists() {
    return Ok(vec![]);
  }

  let content = fs::read_to_string(&ignore_file).context("Failed to read .tildrignore")?;

  let patterns: Vec<String> = content
    .lines()
    .map(|l| l.trim().to_string())
    .filter(|l| !l.is_empty() && !l.starts_with('#'))
    .collect();

  Ok(patterns)
}
