use crate::{GitMode, InfoMode, RepoMode};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SecretMode {
  Add { file: String },
  Remove { file: String },
  List,
  Status { json: bool, verify: bool },
  Encrypt,
  Decrypt { force: bool },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ExcludeMode {
  Add { pattern: String },
  Remove { pattern: String },
  List,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Commands {
  Init {
    repo: Option<String>,
    no_git: bool,
    force: bool,
    quiet: bool,
  },

  Add {
    paths: Option<Vec<String>>,
    profile: Option<String>,
    force: bool,
    dry_run: bool,
    quiet: bool,
    nolink: bool,
    secret: bool,
    allow_secrets: bool,
  },

  Restore {
    targets: Vec<String>,
    profile: Option<String>,
    all: bool,
    dry_run: bool,
    quiet: bool,
    force: bool,
  },

  Unlink {
    targets: Vec<String>,
    profile: Option<String>,
    all: bool,
    dry_run: bool,
    quiet: bool,
    force: bool,
  },

  List {
    tree: bool,
    long: bool,
    source: bool,
    export: Option<String>,
    import: Option<String>,
    less: bool,
    json: bool,
    profile: Option<String>,
  },

  Apply {
    check: bool,
    dry_run: bool,
    force: bool,
    verbose: bool,
    quiet: bool,
    json: bool,
    no_hooks: bool,
  },

  Clean {
    dry_run: bool,
    quiet: bool,
  },

  Repo {
    mode: RepoMode,
  },

  Cat {
    target: Option<String>,
    less: bool,
    profile: Option<String>,
  },

  Status {
    json: bool,
    counter: bool,
    all: bool,
    less: bool,
    profile: Option<String>,
  },

  Doctor {
    fix: bool,
    json: bool,
  },

  Completions {
    shell: String,
  },

  Edit {
    target: Option<String>,
    profile: Option<String>,
  },
  Info {
    mode: InfoMode,
  },
  Git {
    mode: GitMode,
  },
  Sync {
    dry_run: bool,
    quiet: bool,
    force: bool,
    no_hooks: bool,
  },
  Del {
    target: Option<String>,
    profile: Option<String>,
    all: bool,
    dry_run: bool,
    quiet: bool,
    force: bool,
    purge: bool,
  },
  Import {
    url: String,
    dest: Option<String>,
    force: bool,
    quiet: bool,
    dry_run: bool,
  },
  Mv {
    source: Option<String>,
    dest: Option<String>,
    dry_run: bool,
    quiet: bool,
  },
  Secret {
    mode: SecretMode,
  },
  Exclude {
    mode: ExcludeMode,
  },
  Open,
  Stats {
    json: bool,
  },
  Backup {
    mode: BackupMode,
  },
  Suggest {
    add: bool,
  },
  Snapshot {
    output: Option<String>,
  },
  SourcePath {
    target: String,
    profile: Option<String>,
  },
  Group {
    mode: GroupMode,
  },
  Profile {
    mode: ProfileMode,
  },
  Diff {
    target: Option<String>,
    profiles: Vec<String>,
    less: bool,
  },
  Adopt {
    targets: Vec<String>,
    all: bool,
    dry_run: bool,
    force: bool,
  },
  Prune {
    dry_run: bool,
    deep: bool,
  },
  Undo {
    dry_run: bool,
    force: bool,
  },
  Log {
    target: Option<String>,
    limit: Option<usize>,
    patch: bool,
    less: bool,
  },
  Why {
    target: String,
    json: bool,
  },
  Config {
    mode: ConfigMode,
  },
  Hook {
    mode: HookMode,
  },
  /// Candidates for the shell completion scripts.
  Complete {
    kind: CompletionKind,
    word: String,
  },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BackupMode {
  Create {
    output: Option<String>,
  },
  List,
  Restore {
    file: Option<String>,
    to: Option<String>,
    force: bool,
  },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ConfigMode {
  Get { key: Option<String> },
  Set { key: String, value: String },
  Path,
}

/// Moment at which a hook runs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HookEvent {
  Apply,
  Sync,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HookMode {
  Add { event: HookEvent, command: String },
  Remove { number: usize },
  List,
  Approve { force: bool },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CompletionKind {
  Files,
  Profiles,
  Groups,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GroupMode {
  Create {
    name: String,
    files: Vec<String>,
  },
  Add {
    name: String,
    files: Option<Vec<String>>,
  },
  Remove {
    name: String,
    files: Vec<String>,
  },
  Delete {
    name: String,
  },
  Rename {
    from: Option<String>,
    to: Option<String>,
  },
  List,
  Apply {
    name: String,
  },
  Unlink {
    name: String,
  },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ProfileMode {
  Create {
    name: String,
    description: Option<String>,
  },
  Add {
    files: Vec<String>,
    from: String,
    to: String,
  },
  Mv {
    files: Vec<String>,
    from: String,
    to: String,
  },
  Delete {
    name: String,
    dry_run: bool,
    force: bool,
  },
  Rename {
    from: Option<String>,
    to: Option<String>,
    description: Option<String>,
  },
  List {
    long: bool,
    less: bool,
    json: bool,
    name: Option<String>,
  },
  Set {
    /// `None` follows the match rules again.
    name: Option<String>,
  },
  Match {
    name: Option<String>,
    host: Option<String>,
    os: Option<String>,
    env: Option<String>,
    clear: bool,
  },
  Unset,
  Current,
  Migrate {
    dry_run: bool,
  },
}
