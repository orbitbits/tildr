---
layout: doc
part: 2
section: Storage Architecture
menu: tildr
version: "0.4.0"
doc_product: tildr
logo: https://raw.githubusercontent.com/orbitbits/tildr/refs/heads/main/.github/brand/logo-text/compact/tildr-variation-3.svg
title: Repository Model
description: How Tildr stores managed files in the repository, links them into HOME, and which files Git tracks.
date: 2026-04-18 17:59:04 -0300
tags: [Rust, CLI, Declarative, Dotfiles, Synchronization, Reproducible]
permalink: /tildr/documentation/0.4.0/repository-model/
---

## Storage Overview

This page explains where Tildr keeps a managed file, how the symlink in `$HOME`
points to it, and which files of the repository are committed to Git.

Tildr uses a **symlink-based** model where the Git repository serves as the
single source of truth for all managed files.

---

### Source of Truth

For every managed file:

1. The original file is moved from `$HOME` into the Tildr repository
2. A symlink is created at the original location in `$HOME`
3. Future reads and edits happen against the repository-backed file

Files that have no profile are stored under `common/`, which is the storage
root of the shared (`no-profile`) files. Files of a profile are stored under
`profiles/<name>/`.

```text
Before tildr add:
$HOME/.config/nvim/init.lua    →  real file

After tildr add:
$HOME/.config/nvim/init.lua                        →  symlink → ~/.dotfiles/common/.config/nvim/init.lua
~/.dotfiles/common/.config/nvim/init.lua           →  real file
```

This model ensures that:

* The repository always contains the canonical version of each file
* `$HOME` reflects the applied state through symlinks
* `git diff` shows exactly what has changed
* `tildr status` detects any drift between desired and actual state

---

### How Symlinks Work

When you run `tildr add ~/.config/nvim/init.lua`, Tildr:

1. **Moves** the file from `$HOME/.config/nvim/init.lua` to `~/.dotfiles/common/.config/nvim/init.lua`
2. **Creates** a symbolic link at `$HOME/.config/nvim/init.lua` pointing to the repository file
3. **Records** the link in `.tildr/local.json`, which is local to this machine; `tildr prune` uses these records

From this point:

* Editing `$HOME/.config/nvim/init.lua` edits the repository file (they are the same)
* `git status` in the repository shows changes to managed files
* `tildr apply` repairs the symlink if it gets deleted or broken
* `tildr restore` moves the file back to `$HOME` and removes the symlink

---

### Default Paths

| Path | Description |
|------|-------------|
| `~/.dotfiles` | Default repository location |
| `~/.config/tildr/config.toml` | Configuration file |
| `~/.config/tildr/approved-hooks.json` | Hooks approved on this machine (not in the repository) |
| `~/.dotfiles/.tildr/` | Internal Tildr directory (managed by Tildr) |
| `~/.dotfiles/.tildrignore` | User-defined ignore patterns for Tildr |

---

### Internal Directory

Tildr stores internal files in a `.tildr/` directory inside the repository:

```text
~/.dotfiles/.tildr/
├── encrypted-items    # manifest of registered sensitive files (plaintext)
├── encrypted.gpg      # encrypted bundle of sensitive files (GPG)
├── groups.json        # named groups for batch operations
├── hooks.json         # commands that run after apply or sync
├── profiles.json      # profile definitions and match rules, shared by all machines
├── local.json         # this machine's profile choice and created links (not committed)
└── .gitignore         # keeps local.json and other machine files out of Git
```

#### `encrypted-items`

A plaintext manifest file listing the relative paths of all registered sensitive files, one per line. This file is committed to the repository.

```text
.ssh/id_rsa
.ssh/id_rsa.pub
.gnupg/private-keys-v1.d/ABC123.key
```

#### `encrypted.gpg`

An encrypted bundle containing the content of all registered sensitive files, packed into a tar archive and encrypted with GPG. The archive is piped to GPG, so no plaintext archive is written in the repository. This file is committed to the repository.

The bundle is re-encrypted before `tildr sync` pushes changes to the remote, but only when a registered file changed.

Bundles written by Tildr 0.3.3 or older may hold only links for managed files, not their content. Run `tildr secret encrypt` on a machine that still has the files, then `tildr sync`.

#### `groups.json`

A JSON file storing named groups of managed files for batch operations. Groups are created and managed with `tildr group`.

```json
{
  "dev": [".bashrc", ".zshrc", ".tmux.conf"],
  "editor": [".config/nvim/init.lua", ".config/nvim/lua/plugins.lua"]
}
```

#### `hooks.json`

A JSON file with the hooks of the repository, created with `tildr hook add`. It is committed, so the hooks travel with the repository. A hook does not run on another machine until it is approved there with `tildr hook approve`. See [Core Commands](/tildr/documentation/commands/).

#### `profiles.json`

A JSON file storing the profile definitions and their match rules, shared by all machines. Profiles are created and managed with `tildr profile`. The profile that a machine uses is not stored here: a choice made with `tildr profile set` is kept per machine in `.tildr/local.json`, and otherwise the match rules decide.

```json
{
  "profiles": {
    "work": {
      "description": "Work laptop",
      "match": [{ "host": "work-*" }]
    },
    "personal": {
      "description": "Personal desktop",
      "match": [{ "os": "linux", "host": "desktop" }]
    }
  }
}
```

**Important:** These files are managed automatically by Tildr and should not be edited manually.

---

### Repository Structure

A typical Tildr repository looks like this:

```text
~/.dotfiles/
├── .git/                          # Git repository data
├── .gitignore                     # Git ignore rules (repository control file)
├── .tildrignore                   # Tildr ignore patterns (repository control file)
├── .tildr/                        # Internal Tildr directory
│   ├── encrypted-items            # Secret file manifest
│   ├── encrypted.gpg              # Encrypted bundle
│   ├── groups.json                # File groups
│   ├── hooks.json                 # Hooks of the repository
│   ├── profiles.json              # Profile definitions and match rules
│   └── local.json                 # This machine only, not committed
├── common/                        # Files without a profile (no-profile)
│   ├── .bashrc                    # Managed file (real)
│   ├── .zshrc                     # Managed file (real)
│   ├── .gitconfig                 # Managed file (real)
│   ├── .config/
│   │   ├── nvim/
│   │   │   ├── init.lua           # Managed file (real)
│   │   │   └── lua/
│   │   │       └── plugins.lua    # Managed file (real)
│   │   └── starship.toml          # Managed file (real)
│   └── .tmux.conf                 # Managed file (real)
└── profiles/                      # Profile variants
    ├── work/
    │   ├── .bashrc                # Work variant
    │   └── .ssh/config            # Work variant
    └── personal/
        └── .bashrc                # Personal variant
```

And the corresponding `$HOME`, when the active profile is `work`:

```text
$HOME/
├── .bashrc                        → symlink → ~/.dotfiles/profiles/work/.bashrc
├── .zshrc                         → symlink → ~/.dotfiles/common/.zshrc
├── .gitconfig                     → symlink → ~/.dotfiles/common/.gitconfig
├── .config/
│   ├── nvim/
│   │   ├── init.lua               → symlink → ~/.dotfiles/common/.config/nvim/init.lua
│   │   └── lua/
│   │       └── plugins.lua        → symlink → ~/.dotfiles/common/.config/nvim/lua/plugins.lua
│   └── starship.toml              → symlink → ~/.dotfiles/common/.config/starship.toml
└── .tmux.conf                     → symlink → ~/.dotfiles/common/.tmux.conf
```

---

### What Gets Committed

Tildr relies on Git for commits. Which files are committed depends on the
Git ignore rules of the repository: `.tildrignore` only tells Tildr which
files to skip, and it does not keep them out of Git.

| File | Committed? | Description |
|------|------------|-------------|
| Managed files (`common/`, `profiles/<name>/`) | Yes | All files added with `tildr add` |
| `.tildr/encrypted-items` | Yes | Secret file manifest |
| `.tildr/encrypted.gpg` | Yes | Encrypted bundle |
| `.tildr/groups.json` | Yes | File groups |
| `.tildr/hooks.json` | Yes | Hooks of the repository |
| `.tildr/profiles.json` | Yes | Profile definitions and match rules |
| `.tildrignore` | Yes | User-defined ignore patterns |
| `.gitignore` | Yes | Git ignore rules |

Root `.gitignore` and `.tildrignore` are repository control files. The same
filenames under `common/` or `profiles/<name>/` are managed HOME dotfiles, so
`~/.gitignore` can be tracked without colliding with the repository's own
ignore configuration.

What does **not** get committed:

| File | Committed? | Description |
|------|------------|-------------|
| `.git/` | No | Git repository data |
| `.tildr/local.json` | No | This machine's profile choice and links |
| `*.tar`, `*.tmp` in `.tildr/` | No | Temporary files |
| Sensitive files (raw) | No | Only the encrypted bundle is committed |

Files that match `.tildrignore` are not linked by Tildr, but Git still commits
them unless `.gitignore` excludes them. To keep a file out of Git, add it to
`.gitignore`. See [Ignore Patterns](/tildr/documentation/ignore-support/).

---

### Filesystem Constraints

Tildr is designed to operate with the repository and managed files inside the same `$HOME` filesystem.

* The repository is required to live inside `$HOME`
* The repository cannot be `$HOME` itself
* Cross-disk repository layouts are not a supported workflow
* In practice, you should keep the Tildr repository inside your home directory and on the same filesystem as the files you manage

---

### Symbolic Link Behavior

Tildr creates **absolute symlinks** by default. Each symlink points to the full path of the file in the repository:

```sh
readlink ~/.bashrc
# Output: /home/user/.dotfiles/common/.bashrc
```

#### Moving the Repository

If the repository is moved, every symlink breaks, and `tildr apply` cannot find
the repository because it still uses the old path. Move the directory, point
the configuration to the new path, and then relink:

```sh
mv ~/.dotfiles ~/dotfiles-new
tildr config set core.repo '~/dotfiles-new'
tildr apply
```

---

### Idempotency

Tildr operations are designed to be idempotent — running the same command multiple times produces the same result:

* `tildr apply` only creates missing symlinks; existing correct symlinks are skipped
* `tildr add` only adds files that are not already managed
* `tildr unlink` only removes symlinks that point into the repository
* `tildr restore` only restores files that are in the repository

This means you can safely run any command multiple times without side effects.
