use crate::fs::{move_file, move_to_trash};
use anyhow::{Context, Result, bail};
use std::{fs, path::Path};
use tildr_fs::symlink::{is_symlink, is_symlink_to, is_symlink_within, reaches_through_parent};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DeletionMode {
  Trash,
  Purge,
}

impl DeletionMode {
  pub fn label(self) -> &'static str {
    match self {
      Self::Trash => "trash",
      Self::Purge => "purge",
    }
  }

  fn remove(self, path: &Path) -> Result<()> {
    match self {
      Self::Trash => move_to_trash(path),
      Self::Purge if path.is_dir() => {
        fs::remove_dir_all(path)?;
        Ok(())
      }
      Self::Purge => {
        fs::remove_file(path)?;
        Ok(())
      }
    }
  }
}

impl From<bool> for DeletionMode {
  fn from(purge: bool) -> Self {
    if purge { Self::Purge } else { Self::Trash }
  }
}

/// What currently occupies the HOME path of a managed file.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HomeState {
  Absent,
  /// Symlink to this repository file.
  Linked,
  /// Symlink to another file of the repository, such as another profile variant.
  LinkedToOther,
  /// Regular file, directory or symlink that Tildr did not create.
  Unmanaged,
  /// The path reaches the repository file through a symlinked parent directory.
  InsideLinkedDirectory,
}

pub struct ManagedPathOp<'a> {
  home: &'a Path,
  repo: &'a Path,
  repo_root: &'a Path,
}

impl<'a> ManagedPathOp<'a> {
  pub fn new(home: &'a Path, repo: &'a Path, repo_root: &'a Path) -> Self {
    Self {
      home,
      repo,
      repo_root,
    }
  }

  pub fn home_state(&self) -> HomeState {
    if self.home.symlink_metadata().is_err() {
      HomeState::Absent
    } else if reaches_through_parent(self.home, self.repo) {
      HomeState::InsideLinkedDirectory
    } else if is_symlink_to(self.home, self.repo) {
      HomeState::Linked
    } else if is_symlink_within(self.home, self.repo_root) {
      HomeState::LinkedToOther
    } else {
      HomeState::Unmanaged
    }
  }

  /// Move the repository file to HOME. Anything else at the HOME path is only
  /// replaced with `force`, and unmanaged content goes to the trash.
  pub fn restore(&self, force: bool) -> Result<()> {
    match self.home_state() {
      HomeState::Absent | HomeState::Linked => {}
      HomeState::InsideLinkedDirectory => bail!(
        "{} is reached through a symlinked directory; replace that symlink first",
        self.home.display()
      ),
      HomeState::LinkedToOther | HomeState::Unmanaged if !force => bail!(
        "{} exists and is not linked to this file; use --force to replace it",
        self.home.display()
      ),
      HomeState::LinkedToOther => {}
      HomeState::Unmanaged => discard(self.home)?,
    }

    if let Some(parent) = self.home.parent() {
      fs::create_dir_all(parent)?;
    }

    // Renaming over the symlink replaces it in one step, so a failure keeps it.
    move_file(self.repo, self.home)?;
    Ok(())
  }

  /// Delete the repository file and the HOME symlink that points to it.
  /// Returns whether a symlink was removed.
  pub fn delete(&self, mode: DeletionMode) -> Result<bool> {
    let linked = self.home_state() == HomeState::Linked;

    if self.repo.exists() {
      mode.remove(self.repo)?;
    }
    if linked {
      fs::remove_file(self.home)?;
    }

    Ok(linked)
  }

  /// Remove the HOME symlink if it points inside `scope`.
  pub fn unlink(&self, scope: UnlinkScope) -> Result<bool> {
    let state = self.home_state();
    let removable = state == HomeState::Linked
      || (scope == UnlinkScope::Repository && state == HomeState::LinkedToOther);

    if removable {
      fs::remove_file(self.home)?;
    }
    Ok(removable)
  }
}

/// Which symlinks [`ManagedPathOp::unlink`] may remove.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UnlinkScope {
  /// Only a symlink to the given repository file.
  ExactFile,
  /// Any symlink into the repository.
  Repository,
}

/// Take a user path out of the way: symlinks are removed, content is trashed.
pub fn discard(path: &Path) -> Result<()> {
  if is_symlink(path) {
    fs::remove_file(path)?;
    return Ok(());
  }

  move_to_trash(path).with_context(|| {
    format!(
      "could not move {} to the trash, so it was left untouched",
      path.display()
    )
  })
}

pub fn cleanup_empty_ancestors(root: &Path, relative: &Path) {
  let mut current = root.join(relative).parent().map(|path| path.to_path_buf());

  while let Some(dir) = current {
    if dir == root {
      break;
    }

    if fs::read_dir(&dir)
      .map(|mut entries| entries.next().is_none())
      .unwrap_or(false)
    {
      let _ = fs::remove_dir(&dir);
      current = dir.parent().map(|path| path.to_path_buf());
    } else {
      break;
    }
  }
}
