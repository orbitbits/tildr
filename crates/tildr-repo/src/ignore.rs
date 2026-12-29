use std::path::{Path, PathBuf};

use anyhow::Result;
use ignore::gitignore::{Gitignore, GitignoreBuilder};

pub struct IgnoreMatcher {
  matcher: Gitignore,
  root: PathBuf,
}

impl IgnoreMatcher {
  /// Creates a matcher based on `.tildrignore` at the repository root.
  pub fn from_repo(repo_path: &Path) -> Result<Self> {
    let mut builder = GitignoreBuilder::new(repo_path);

    let ignore_file = repo_path.join(".tildrignore");

    if ignore_file.exists() {
      builder.add(ignore_file);
    }

    let matcher = builder.build()?;

    Ok(Self {
      matcher,
      root: repo_path.to_path_buf(),
    })
  }

  /// Checks whether a repository path or a HOME-relative path is ignored.
  ///
  /// Patterns describe HOME paths, so `common/.config/app` is matched as
  /// `.config/app`. Patterns that name the storage path itself also work.
  pub fn is_ignored(&self, path: &Path) -> bool {
    let relative = path.strip_prefix(&self.root).unwrap_or(path);
    let is_dir = path.is_dir();
    let logical = logical_path(relative);

    let matches = [relative, logical]
      .into_iter()
      .filter(|candidate| !candidate.as_os_str().is_empty() && candidate.is_relative())
      .map(|candidate| self.matcher.matched_path_or_any_parents(candidate, is_dir));

    let mut ignored = false;
    for matched in matches {
      if matched.is_whitelist() {
        return false;
      }
      ignored |= matched.is_ignore();
    }
    ignored
  }

  /// The `.tildrignore` pattern that excludes a HOME-relative path.
  pub fn matching_pattern(&self, relative: &Path) -> Option<String> {
    match self.matcher.matched_path_or_any_parents(relative, false) {
      ignore::Match::Ignore(glob) => Some(glob.original().to_string()),
      _ => None,
    }
  }
}

/// Strip `common/` or `profiles/<name>/` from a repository-relative path.
fn logical_path(relative: &Path) -> &Path {
  if let Ok(logical) = relative.strip_prefix("common") {
    return logical;
  }

  if let Ok(rest) = relative.strip_prefix("profiles") {
    let mut components = rest.components();
    components.next();
    return components.as_path();
  }

  relative
}
