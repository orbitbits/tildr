mod integration;
pub use integration::{
  GitIntegration, GitStatusIssue, GitStatusIssueKind, detect_git_available, git_command,
};

#[cfg(test)]
mod tests;
