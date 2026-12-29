#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GitMode {
  Status,
  /// Any other Git command, with its arguments.
  Run(Vec<String>),
}
