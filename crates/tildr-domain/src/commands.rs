use crate::{GitMode, InfoMode, RepoMode};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SecretMode {
  Add { file: String },
  Remove { file: String },
  List,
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
    profile: Option<String>,
  },

  Apply {
    check: bool,
    dry_run: bool,
    force: bool,
    verbose: bool,
    quiet: bool,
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

  Doctor,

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
  Stats,
  Backup {
    output: Option<String>,
  },
  Suggest,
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
    name: Option<String>,
  },
  Set {
    name: String,
  },
  Unset,
  Current,
  Migrate {
    dry_run: bool,
  },
}
