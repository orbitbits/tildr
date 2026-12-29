use anyhow::Result;
use std::{
  ffi::OsStr,
  path::{Path, PathBuf},
  process::{Command, ExitStatus},
};

pub struct GitIntegration {
  pub repo_path: PathBuf,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GitStatusIssueKind {
  Untracked,
  Uncommitted,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GitStatusIssue {
  pub kind: GitStatusIssueKind,
  pub path: String,
}

/// Variables that git sets for its hooks. Inherited, they would make a command
/// use the index or the repository of the project whose hook called Tildr.
const REPOSITORY_VARIABLES: [&str; 8] = [
  "GIT_ALTERNATE_OBJECT_DIRECTORIES",
  "GIT_COMMON_DIR",
  "GIT_DIR",
  "GIT_INDEX_FILE",
  "GIT_NAMESPACE",
  "GIT_OBJECT_DIRECTORY",
  "GIT_PREFIX",
  "GIT_WORK_TREE",
];

/// A `git` process that depends only on its arguments and directory.
pub fn git_command() -> Command {
  let mut command = Command::new("git");
  for variable in REPOSITORY_VARIABLES {
    command.env_remove(variable);
  }
  command
}

impl GitIntegration {
  pub fn new(repo_path: PathBuf) -> Self {
    Self { repo_path }
  }

  pub fn is_git_repo(&self) -> bool {
    self.repo_path.join(".git").exists()
  }

  pub fn init(&self) -> Result<()> {
    let output = git_command()
      .arg("init")
      .current_dir(&self.repo_path)
      .output()?;
    if !output.status.success() {
      anyhow::bail!(
        "git init failed: {}",
        String::from_utf8_lossy(&output.stderr)
      );
    }
    Ok(())
  }

  pub fn add_all(&self) -> Result<()> {
    let output = git_command()
      .args(["add", "-A"])
      .current_dir(&self.repo_path)
      .output()?;
    if !output.status.success() {
      anyhow::bail!(
        "git add failed: {}",
        String::from_utf8_lossy(&output.stderr)
      );
    }
    Ok(())
  }

  pub fn commit(&self, message: &str) -> Result<()> {
    let output = git_command()
      .args(["commit", "-m", message])
      .current_dir(&self.repo_path)
      .output()?;
    if !output.status.success() {
      anyhow::bail!(
        "git commit failed: {}",
        String::from_utf8_lossy(&output.stderr)
      );
    }
    Ok(())
  }

  pub fn auto_commit(&self, message: &str) -> Result<()> {
    if !self.is_git_repo() {
      return Ok(());
    }
    if let Some(operation) = self.unfinished_operation()? {
      anyhow::bail!(
        "{operation} in {}; finish it with git before Tildr commits again",
        self.repo_path.display()
      );
    }
    self.add_all()?;
    if !self.has_staged_changes()? {
      return Ok(());
    }
    self.commit(message)?;
    Ok(())
  }

  /// Describe a merge, rebase or similar operation left unfinished by the user.
  /// Staging everything in that state would commit conflict markers.
  pub fn unfinished_operation(&self) -> Result<Option<&'static str>> {
    const MARKERS: &[(&str, &str)] = &[
      ("MERGE_HEAD", "a merge is in progress"),
      ("rebase-merge", "a rebase is in progress"),
      ("rebase-apply", "a rebase is in progress"),
      ("CHERRY_PICK_HEAD", "a cherry-pick is in progress"),
      ("REVERT_HEAD", "a revert is in progress"),
    ];

    let git_dir = PathBuf::from(self.stdout(&["rev-parse", "--git-dir"])?.trim());
    let git_dir = self.repo_path.join(git_dir);
    if let Some((_, description)) = MARKERS
      .iter()
      .find(|(marker, _)| git_dir.join(marker).exists())
    {
      return Ok(Some(description));
    }

    let unmerged = self.stdout(&["ls-files", "--unmerged"])?;
    Ok((!unmerged.is_empty()).then_some("there are unresolved conflicts"))
  }

  /// Run git in the repository and return what it printed.
  pub fn stdout<S: AsRef<OsStr>>(&self, args: &[S]) -> Result<String> {
    let output = git_command()
      .args(args)
      .current_dir(&self.repo_path)
      .output()?;
    if !output.status.success() {
      anyhow::bail!(
        "git {} failed: {}",
        args
          .first()
          .map(|arg| arg.as_ref().to_string_lossy())
          .unwrap_or_default(),
        String::from_utf8_lossy(&output.stderr).trim()
      );
    }
    Ok(String::from_utf8_lossy(&output.stdout).into_owned())
  }

  /// Run git in the repository, connected to the terminal.
  pub fn passthrough(&self, args: &[String]) -> Result<ExitStatus> {
    Ok(
      git_command()
        .args(args)
        .current_dir(&self.repo_path)
        .status()?,
    )
  }

  /// Whether `path` is committed exactly as it is on disk.
  pub fn is_committed(&self, path: &Path) -> bool {
    let relative = path.strip_prefix(&self.repo_path).unwrap_or(path);
    let clean = |args: &[&str]| {
      git_command()
        .args(["--literal-pathspecs"])
        .args(args)
        .arg("--")
        .arg(relative)
        .current_dir(&self.repo_path)
        .output()
        .is_ok_and(|output| output.status.success())
    };
    clean(&["ls-files", "--error-unmatch"]) && clean(&["diff", "--quiet", "HEAD"])
  }

  /// Unified diff between two files, or `None` when they are equal. The files
  /// do not have to be in the repository.
  pub fn diff_files(old: &Path, new: &Path) -> Result<Option<String>> {
    let output = git_command()
      .args(["diff", "--no-index", "--no-color", "--no-ext-diff", "--"])
      .arg(old)
      .arg(new)
      .output()?;
    match output.status.code() {
      Some(0) => Ok(None),
      Some(1) => Ok(Some(String::from_utf8_lossy(&output.stdout).into_owned())),
      _ => anyhow::bail!(
        "git diff failed: {}",
        String::from_utf8_lossy(&output.stderr).trim()
      ),
    }
  }

  fn has_staged_changes(&self) -> Result<bool> {
    let output = git_command()
      .args(["diff", "--cached", "--quiet", "--exit-code"])
      .current_dir(&self.repo_path)
      .output()?;

    match output.status.code() {
      Some(0) => Ok(false),
      Some(1) => Ok(true),
      _ => anyhow::bail!(
        "git diff --cached failed: {}",
        String::from_utf8_lossy(&output.stderr)
      ),
    }
  }

  pub fn status_issues(&self) -> Result<Vec<GitStatusIssue>> {
    let output = git_command()
      .args(["status", "--porcelain"])
      .current_dir(&self.repo_path)
      .output()?;

    if !output.status.success() {
      anyhow::bail!(
        "git status failed: {}",
        String::from_utf8_lossy(&output.stderr)
      );
    }

    Ok(parse_status_issues(&String::from_utf8_lossy(
      &output.stdout,
    )))
  }
}

pub fn detect_git_available() -> bool {
  detect_git_available_with(std::env::consts::OS, |program, executable| {
    Command::new(program)
      .arg(executable)
      .output()
      .map(|output| output.status.success())
  })
}

pub(crate) fn detect_git_available_with<F>(os: &str, mut runner: F) -> bool
where
  F: FnMut(&str, &str) -> std::io::Result<bool>,
{
  let (program, executable) = git_locator_command(os);
  runner(program, executable).unwrap_or(false)
}

pub(crate) fn git_locator_command(os: &str) -> (&'static str, &'static str) {
  if os == "windows" {
    ("where", "git")
  } else {
    ("which", "git")
  }
}

pub fn parse_status_issues(output: &str) -> Vec<GitStatusIssue> {
  output.lines().filter_map(parse_status_line).collect()
}

fn parse_status_line(line: &str) -> Option<GitStatusIssue> {
  let bytes = line.as_bytes();
  if bytes.len() < 3 {
    return None;
  }

  let path = line[3..].trim().to_string();
  if path.is_empty() {
    return None;
  }

  match (bytes[0], bytes[1]) {
    (b'?', b'?') => Some(GitStatusIssue {
      kind: GitStatusIssueKind::Untracked,
      path,
    }),
    (left, right) if left != b' ' || right != b' ' => Some(GitStatusIssue {
      kind: GitStatusIssueKind::Uncommitted,
      path,
    }),
    _ => None,
  }
}
