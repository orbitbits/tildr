---
layout: doc
part: 3
section: Setup & Options
menu: tildr
version: "0.4.0"
doc_product: tildr
logo: https://raw.githubusercontent.com/orbitbits/tildr/refs/heads/main/.github/brand/logo-text/compact/tildr-variation-3.svg
title: Configuration Reference
description: The settings of config.toml, their defaults and the environment variables that Tildr reads.
date: 2026-04-18 17:59:04 -0300
tags: [Rust, CLI, Declarative, Dotfiles, Synchronization, Reproducible]
permalink: /tildr/documentation/0.4.0/configuration/
---

<!-- markdownlint-disable MD060 -->

## Settings Overview

Tildr stores its user configuration in TOML format at `~/.config/tildr/config.toml`.

The configuration file is created by `tildr init`. It can also be updated by `tildr import` and when Tildr saves an interactively selected GPG key. If the file does not exist, all defaults are applied silently at runtime.

---

### Configuration File Location

| Platform         | Path                                      |
|------------------|-------------------------------------------|
| Linux / macOS    | `$XDG_CONFIG_HOME/tildr/config.toml`      |
| Fallback         | `$HOME/.config/tildr/config.toml`         |

Tildr uses the XDG Base Directory specification when available. On systems where XDG is not configured, it falls back to `$HOME/.config/tildr/config.toml`.

---

### Full Configuration Example

```toml
[core]
repo = "~/.dotfiles"
search_threshold = 15
color = true
# file_manager = "nautilus"

[git]
available = true
# enable = true          # optional: explicitly enable/disable Git operations
auto_commit = true
sync_remote = "origin"
sync_branch = "main"

[crypto]
mode = "symmetric"
# gpg_key = ""           # only used when mode = "asymmetric"
```

---

### `[core]` Section

Core settings control the repository path, interactive behavior, and output formatting.

| Field | Type | Default | Description |
|-------|------|---------|-------------|
| `repo` | `String` | `"~/.dotfiles"` | Path to the Tildr repository. Accepts `~/...`, `$HOME/...`, or an absolute path inside `$HOME`. |
| `search_threshold` | `Integer` | `15` | Number of managed files above which interactive pickers show a fuzzy search step before the selection list. |
| `color` | `Boolean` | `true` | When `false`, disables all colored output by setting `NO_COLOR=1` before dispatch. Also respected if `NO_COLOR` is already set in the environment. |
| `file_manager` | `String` | `""` | Optional file manager executable used by `tildr open`. When empty or unset, Tildr uses the system default file manager. |

#### `core.repo`

The repository path must satisfy these constraints:

* Must be inside `$HOME`
* Cannot be `$HOME` itself
* Must be on the same filesystem as `$HOME` (no cross-disk layouts)

```toml
# Good
repo = "~/.dotfiles"
repo = "~/.config/dotfiles"
repo = "/home/user/.dotfiles"

# Bad — outside $HOME
repo = "/opt/dotfiles"

# Bad — is $HOME itself
repo = "~"
```

#### `core.search_threshold`

When the number of managed files exceeds this threshold, interactive pickers (used by `tildr add`, `tildr cat`, `tildr edit`, `tildr unlink`, `tildr restore`, `tildr del`, `tildr mv`) display a search input before the file list. Type a fragment to filter by fuzzy match, or press Enter with empty input to see the full list.

```toml
# Show search immediately for any number of files
search_threshold = 0

# Only show search for 50+ files
search_threshold = 50
```

#### `core.color`

Controls whether Tildr uses ANSI color codes in terminal output.

```toml
# Disable colors in output
color = false
```

#### `core.file_manager`

Overrides the file manager used when Tildr opens a directory.

When this value is empty or omitted, Tildr uses the operating system default for directories. On Linux, that usually means the XDG `inode/directory` association.

Set it to an executable name when you want Tildr to open directories with a specific file manager without changing the desktop-wide default:

```toml
[core]
file_manager = "nautilus"
```

Other examples:

```toml
file_manager = "hyprfm"
file_manager = "nemo"
file_manager = "thunar"
```

This setting is used by `tildr open`. Interactive file pickers, such as `tildr add` with no path, are handled by the platform file picker backend and do not use this setting.

Colors are also disabled when the `NO_COLOR` environment variable is set:

```sh
NO_COLOR=1 tildr status
```

---

### `[git]` Section

Git settings control version control integration, automatic commits, and the ability to disable Git operations entirely.

| Field | Type | Default | Description |
|-------|------|---------|-------------|
| `available` | `Boolean` | `true` | Whether Git was detected by `tildr init`. Written automatically by Tildr. |
| `enable` | `Boolean` | *unset* | Optional override. When explicitly set to `false`, disables all Git operations even if Git is installed. |
| `auto_commit` | `Boolean` | `true` | When `true`, auto-runs `git add -A && git commit` after mutating commands and before `tildr sync`. |
| `sync_remote` | `String` | `""` | Remote used by `tildr sync` when the current branch has no Git upstream. |
| `sync_branch` | `String` | `""` | Remote branch used with `sync_remote`. When empty, `tildr sync` uses the current branch name. |

#### `git.available`

This field is written automatically by `tildr init` based on whether Git was found in `PATH` at initialization time. You should not edit this field manually.

#### `git.enable`

This is an optional override that allows you to disable Git operations without uninstalling Git. When set to `false`:

* Auto-commit is skipped for every command
* `tildr init` does not run `git init`
* `tildr secret add` does not remove an already committed file from Git tracking
* `tildr git` still runs Git commands in the repository; the setting does not block it
* `tildr sync` stops with an error

```toml
[git]
# Explicitly disable all Git operations
enable = false
```

When unset (the default), Git operations are enabled if `git.available = true`.

#### `git.auto_commit`

When `true`, Tildr automatically commits changes after these commands:

| Command | Auto-commit behavior |
|---------|---------------------|
| `tildr add` | Commits after adding files |
| `tildr restore` | Commits after restoring files |
| `tildr del` | Commits after deleting files |
| `tildr mv` | Commits after moving/renaming files |
| `tildr secret add` | Commits after registering a secret file |
| `tildr secret rm` | Commits after unregistering a secret file |
| `tildr secret encrypt` | Commits after re-encrypting the bundle |
| `tildr exclude add` | Commits after adding an ignore pattern |
| `tildr exclude rm` | Commits after removing an ignore pattern |
| `tildr group create` | Commits after creating a group |
| `tildr group add` | Commits after adding files to a group |
| `tildr group rm` | Commits after removing files from a group |
| `tildr group rename` | Commits after renaming a group |
| `tildr group delete` | Commits after deleting a group |
| `tildr profile create` | Commits after creating a profile |
| `tildr profile add` | Commits after copying files between profiles |
| `tildr profile mv` | Commits after moving files between profiles |
| `tildr profile del` | Commits after deleting a profile |
| `tildr profile rename` | Commits after renaming a profile |
| `tildr profile set <name>` | Commits pending repository changes; the choice itself is stored in `local.json`, so normally there is nothing to commit |
| `tildr profile unset` | Commits pending repository changes; the choice itself is stored in `local.json` |
| `tildr profile match` | Commits the changed match rules in `profiles.json` |
| `tildr profile migrate` | Commits after moving shared files into `common/` |
| `tildr adopt` | Commits after taking the `$HOME` versions into the repository |
| `tildr hook add` | Commits after adding a hook |
| `tildr hook rm` | Commits after removing a hook |
| `tildr sync` | Commits pending repository changes before fetching, pulling, merging, or pushing |

`tildr undo` does not use this setting for its own commit: it creates a revert commit with `git revert`. It only undoes operations that were committed, so the operations to undo must have been made with auto-commit enabled.

Commands that do **not** trigger auto-commit: `tildr apply`, `tildr unlink`, `tildr prune`, `tildr status`, `tildr list`, `tildr diff`, `tildr log`, `tildr why`, `tildr config`, `tildr hook approve`, `tildr profile set --auto`, `tildr git`, `tildr doctor`.

```toml
[git]
# Disable automatic commits
auto_commit = false
```

#### `git.sync_remote` and `git.sync_branch`

`tildr sync` first uses the current branch's Git upstream, such as `origin/main`. If the branch has no upstream configured, it falls back to these settings:

```toml
[git]
auto_commit = true
sync_remote = "origin"
sync_branch = "main"
```

Resolution order:

1. If the current branch has an upstream, Tildr syncs with that upstream.
2. If there is no upstream and `git.sync_remote` is set, Tildr uses that remote.
3. If `git.sync_branch` is set, Tildr uses that branch on the configured remote.
4. If `git.sync_branch` is empty, Tildr uses the current local branch name.
5. If there is no upstream and `git.sync_remote` is empty, `tildr sync` stops with an explanation and shows how to configure the remote.

Recommended configuration when your dotfiles repository does not set a Git upstream locally:

```toml
[git]
auto_commit = true
sync_remote = "origin"
sync_branch = "main"
```

With this configuration, `tildr sync` can commit local changes, fetch `origin/main`, pull or merge remote changes when possible, reapply the effective profile, re-encrypt registered secrets before pushing, and push the result back to `origin/main`.

If the remote has changes that cannot be merged cleanly, Tildr undoes the merge and reports the conflicting files, so you can resolve them manually before running `tildr sync` again.

#### Git Operations Logic

Tildr determines whether Git operations are enabled using this logic:

```text
operations_enabled  = git.available AND git.enable != false
auto_commit_enabled = git.auto_commit AND operations_enabled
```

---

### `[crypto]` Section

Encryption settings control how `tildr secret` encrypts and decrypts sensitive files.

| Field | Type | Default | Description |
|-------|------|---------|-------------|
| `mode` | `String` | `"symmetric"` | Encryption mode. Accepted values: `"symmetric"` or `"asymmetric"`. |
| `gpg_key` | `String` | `""` (empty) | GPG key ID or email for asymmetric mode. When empty, Tildr prompts on first use and saves the choice. |

#### `crypto.mode`

Tildr supports two GPG encryption modes:

**Symmetric** (default):

* No key pair required — only a passphrase
* GPG prompts for the passphrase via the system pinentry on first use
* The same passphrase must be used to decrypt on any machine
* Simpler setup, suitable for single-user environments

**Asymmetric**:

* Uses an existing GPG key pair — no separate passphrase to remember
* `crypto.gpg_key` must be set to the recipient key ID or email
* Decryption uses the private key silently (subject to GPG Agent caching)
* Preferred when you already manage GPG keys and want to reuse them on each machine

```toml
[crypto]
# Symmetric mode (default)
mode = "symmetric"

# Asymmetric mode
mode = "asymmetric"
gpg_key = "user@example.com"
```

#### `crypto.gpg_key`

Only used when `crypto.mode = "asymmetric"`. Specifies the GPG key ID or email address used for encryption.

If left empty, Tildr will:

1. List all available GPG secret keys
2. If only one key exists, use it automatically
3. If multiple keys exist, show an interactive selection prompt
4. Save the chosen key to `config.toml` for future use

```toml
[crypto]
# By key ID
gpg_key = "ABC123DEF456"

# By email
gpg_key = "user@example.com"
```

---

### Configuration Loading Behavior

1. Tildr loads `config.toml` on startup
2. If the file does not exist, all defaults are applied silently
3. Missing fields within an existing file fall back to their defaults
4. Config writes are limited to initialization, import, `tildr config set` and saving an explicitly selected GPG key
5. `tildr secret` may update `crypto.gpg_key` after interactive key selection

---

### Environment Variables

Tildr reads the following environment variables:

| Variable | Effect |
|----------|--------|
| `VISUAL` | Editor used by `tildr edit`. Checked first; it may include arguments, such as `code --wait`. |
| `EDITOR` | Editor used by `tildr edit` when `VISUAL` is not set. Falls back to `nano`. |
| `PAGER` | Pager used by every command that accepts `--less`. Defaults to `less -RFX`. |
| `NO_COLOR` | When set (any value), disables colored output. Equivalent to `core.color = false`. |

Tildr also sets `TILDR_HOOK` and `TILDR_REPO` for the hooks it runs. See `tildr hook`.

---

### Viewing Current Configuration

Use `tildr config get` to show every setting, or `tildr config get <key>` for one of them:

```sh
tildr config get
tildr config get git.auto_commit
tildr config path
```

To print the file itself, use `tildr cat config`. It prints the file to the terminal; it does not open an editor.

### Changing Settings

`tildr config set <key> <value>` validates the value and rewrites `config.toml`. Comments in the file are lost when it is rewritten. An empty value clears `git.enable`, `core.file_manager`, `git.sync_remote`, `git.sync_branch` and `crypto.gpg_key`. The command works before `tildr init`.

### Hook Approvals

Hooks are stored in the repository (`.tildr/hooks.json`), but they run only after they are approved on this machine. The approvals are kept in `approved-hooks.json`, next to `config.toml`, outside the repository. See `tildr hook` in [Core Commands](/tildr/documentation/commands/).
