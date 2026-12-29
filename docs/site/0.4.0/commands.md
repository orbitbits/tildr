---
layout: doc
part: 7
section: CLI Reference
menu: tildr
version: "0.4.0"
doc_product: tildr
logo: https://raw.githubusercontent.com/orbitbits/tildr/refs/heads/main/.github/brand/logo-text/compact/tildr-variation-3.svg
title: Core Commands
description: Reference of every Tildr command, grouped by task, with options, behavior and examples.
date: 2026-04-18 17:59:04 -0300
tags: [Rust, CLI, Declarative, Dotfiles, Synchronization, Reproducible]
permalink: /tildr/documentation/0.4.0/commands/
---

This page describes every Tildr command. The commands are grouped by task, and each section gives the usage, the options, the behavior and an example. Read the conventions first: they apply to all commands.

## Conventions

### Path Input

A path argument is resolved in this order: `~`, `$HOME` and absolute paths are used as they are; a relative path that starts with `./` or `../`, or that already exists, is taken from the current directory when that directory is inside `$HOME`; any other relative path is taken from `$HOME`. Paths outside `$HOME` are refused. See [Resolution Rules](/tildr/documentation/path-resolution/).

```sh
tildr add .config/starship.toml
tildr add ~/.config/starship.toml
tildr add $HOME/.config/starship.toml
```

`add`, `restore` and `unlink` accept several files in one call. Quote paths that contain spaces:

```sh
tildr unlink '.config/my app/config.toml' .config/nvim/init.lua
```

### Dry Run

Commands that change files accept `-n` or `--dry-run`. They show what would happen without changing anything, and they never ask for confirmation. The commands with `--dry-run` are `add`, `adopt`, `apply`, `clean`, `del`, `import`, `mv`, `prune`, `restore`, `undo`, `unlink`, `sync`, `profile del` and `profile migrate`.

In `tildr log`, `-n` is the limit on the number of commits, not a dry run.

### JSON Output

These commands accept `--json` and print the result as JSON instead of text: `list`, `stats`, `doctor`, `profile list`, `why`, `status` and `secret status`. `apply --json` requires `--check`.

### Profiles

Files that have no profile are shared files: they are stored in `common/` and shown as `no profile`. A profile variant is stored in `profiles/<name>/` and overrides a shared file with the same path while its profile is active.

Commands that accept `--profile <name>` use that variant. `--profile no-profile` selects the shared files. Without `--profile`, a command uses the active profile of this machine. See [Repository Model](/tildr/documentation/repository-model/).

### Exit Status

Tildr exits with `0` on success, `1` on an error and `2` on a usage error. These commands exit with a non-zero status when they find a problem: `status` (not with `--all` or `--counter`), `apply --check`, `doctor` and `secret status`. `tildr diff` exits with `0` even when files differ. `tildr git` returns the exit code of Git.

## Command Overview

| Group | Command | Purpose |
|-------|---------|---------|
| Setup | `tildr init` | Create the repository and the configuration file |
| Setup | `tildr import` | Clone a repository from a URL and apply it |
| Setup | `tildr config` | Read or change the settings in `config.toml` |
| Setup | `tildr completions` | Print a shell completion script |
| Setup | `tildr info` | Show the credits or the license |
| Manage Files | `tildr add` | Move files into the repository and link them |
| Manage Files | `tildr adopt` | Take the `$HOME` version of a file into the repository |
| Manage Files | `tildr restore` | Move managed files back to `$HOME` |
| Manage Files | `tildr unlink` | Remove links from `$HOME`; the repository is unchanged |
| Manage Files | `tildr del` | Delete managed files from the repository |
| Manage Files | `tildr mv` | Rename or move a managed file in the repository |
| Manage Files | `tildr edit` | Open a managed file in the editor |
| Manage Files | `tildr cat` | Print the content of a managed file |
| Manage Files | `tildr suggest` | Find common dotfiles in `$HOME` that could be managed |
| Manage Files | `tildr open` | Open the repository in a file manager |
| Inspect | `tildr status` | Show link problems; `--all` shows the full table |
| Inspect | `tildr list` | List managed files as `$HOME` paths |
| Inspect | `tildr diff` | Show differences between the repository and `$HOME`, or between profiles |
| Inspect | `tildr why` | Explain the active profile and the storage place of a file |
| Inspect | `tildr log` | Show the Git history of the repository or of a file |
| Inspect | `tildr stats` | Show statistics about managed files |
| Inspect | `tildr doctor` | Check the Tildr environment; `--fix` repairs links |
| Inspect | `tildr source-path` | Print the repository path of a managed file |
| Inspect | `tildr repo path` | Print the path of the repository |
| Apply and Repair | `tildr apply` | Create or repair links in `$HOME` |
| Apply and Repair | `tildr prune` | Remove links into the repository whose file is gone |
| Apply and Repair | `tildr clean` | Remove empty directories in profile storage |
| Apply and Repair | `tildr undo` | Undo the last committed Tildr operation |
| Organize | `tildr profile` | Manage profile variants, the active profile and match rules |
| Organize | `tildr group` | Manage named groups of managed files |
| Organize | `tildr exclude` | Manage the patterns of `.tildrignore` |
| Organize | `tildr hook` | Manage the commands that run after `apply` or `sync` |
| Secrets | `tildr secret` | Encrypt sensitive files with GPG and check their state |
| Synchronize and Back Up | `tildr sync` | Synchronize the repository with its Git remote |
| Synchronize and Back Up | `tildr git` | Run Git commands in the repository |
| Synchronize and Back Up | `tildr backup` | Create, list and restore backups |
| Synchronize and Back Up | `tildr snapshot` | Generate a bootstrap script for a new machine |

## Setup

### `tildr init`

Initializes the Tildr repository and writes the user configuration file.

```sh
tildr init
tildr init --repo ~/.dotfiles-work
tildr init --no-git
tildr init --force
tildr init --quiet
```

Options:

| Flag            | Short| Description                                |
|-----------------|------|--------------------------------------------|
| `--repo <PATH>` | `-r` | Repository path, must be inside `$HOME`    |
| `--no-git`      |      | Skip `git init`                            |
| `--force`       | `-f` | Reinitialize even if config already exists |
| `--quiet`       | `-q` | Suppress output                            |

Behavior:

* Creates the repository directory
* Writes `~/.config/tildr/config.toml`
* Detects whether Git is available in `PATH`
* Writes `[git].available` to the config
* Initializes a Git repository only when Git is available and `--no-git` is not used
* Refuses `$HOME` itself as the repository root
* Refuses repositories outside `$HOME`
* Without `--repo`, keeps the repository already set in the configuration (`~/.dotfiles` by default)
* If already initialized and `--force` is not passed, refreshes the saved Git availability state

---

### `tildr import`

Clones a remote dotfiles repository and applies it.

```sh
tildr import <URL> [DEST]
tildr import https://github.com/user/dotfiles
tildr import https://github.com/user/dotfiles ~/.dotfiles
tildr import https://github.com/user/dotfiles --force
```

Arguments:

| Argument | Description                                                   |
|----------|---------------------------------------------------------------|
| `<URL>`  | Git repository URL to clone                                   |
| `[DEST]` | Optional local destination path (default: `~/.dotfiles`)     |

Options:

| Flag              | Short | Description                                                        |
|-------------------|-------|--------------------------------------------------------------------|
| `--force`         | `-f`  | Overwrite existing config if it points to a different repo         |
| `--dry-run`       | `-n`  | Show what would be done without making changes                     |
| `--quiet`         | `-q`  | Suppress output                                                    |

Behavior:

* Clones the Git repository to the specified destination (or `~/.dotfiles`)
* Creates or updates `~/.config/tildr/config.toml` with the repository path
* Automatically runs `apply` to establish symlinks
* Destination must be inside `$HOME`
* Refuses to overwrite a config pointing to a different repository unless `--force` is used

---

### `tildr config`

Reads and changes the settings of `config.toml`.

```sh
tildr config get
tildr config get git.auto_commit
tildr config set git.auto_commit true
tildr config set git.sync_remote ''
tildr config path
```

Subcommands:

| Subcommand           | Description                                             |
|----------------------|---------------------------------------------------------|
| `get [key]`          | Show one setting, or all of them                        |
| `set <key> <value>`  | Change a setting; the value is validated                |
| `path`               | Print the path of `config.toml`                         |

Behavior:

* Works before `tildr init`
* Keys: `core.repo`, `core.search_threshold`, `core.color`, `core.file_manager`, `git.available`, `git.enable`, `git.auto_commit`, `git.sync_remote`, `git.sync_branch`, `crypto.mode`, `crypto.gpg_key`
* Booleans accept `true` or `false`; `crypto.mode` accepts `symmetric` or `asymmetric`
* An empty value clears `git.enable`, `core.file_manager`, `git.sync_remote`, `git.sync_branch` and `crypto.gpg_key`
* `set` rewrites `config.toml`, so comments in the file are lost

---

### `tildr completions`

Generates shell completion scripts.

```sh
tildr completions bash
tildr completions zsh
tildr completions fish
```

Argument:

The shell to generate completions for: `bash`, `zsh`, `fish`, `powershell`, or `elvish`.

The `bash`, `zsh` and `fish` scripts complete managed files, profiles and groups. Regenerate and reinstall the script after each update of Tildr.

Installation:

**Bash:**

```sh
mkdir -p ~/.local/share/bash-completion/completions && tildr completions bash > ~/.local/share/bash-completion/completions/tildr
```

**Zsh (Oh My Zsh):**

```sh
tildr completions zsh > ~/.oh-my-zsh/completions/_tildr
```

**Zsh (vanilla):**

Add the following to `~/.zshrc`:

```sh
fpath=(~/.zfunc $fpath)
autoload -Uz compinit && compinit
```

Then install the completions:

```sh
tildr completions zsh > ~/.zfunc/_tildr
```

Finally, restart your shell or run `exec zsh` for the changes to take effect.

**Fish:**

```sh
tildr completions fish > ~/.config/fish/completions/tildr.fish
```

Behavior:

* Generates and outputs shell-specific completion scripts
* No interactive installation — output is printed to stdout for you to redirect or pipe
* Each shell has its own completion script format and installation location

---

### `tildr info`

Displays project metadata.

```sh
tildr info credits
tildr info license
```

Modes:

| Mode      | Output                                                                     |
|-----------|----------------------------------------------------------------------------|
| `credits` | Build metadata, repository URL, license, commit hash, maintainer, homepage |
| `license` | Installed license text, opened through a pager when available              |

---

## Manage Files

### `tildr add`

Adds a file or a directory tree from `$HOME` into the repository and replaces each file with a symlink.

```sh
tildr add ~/.bashrc
tildr add ~/.config/nvim
tildr add ~/.config/starship.toml
tildr add $HOME/.config/starship.toml
tildr add ~/.config/nvim/init.lua --dry-run
tildr add ~/.bashrc ~/.config/nvim/init.lua
tildr add ~/.config/app01.json --nolink
tildr add ~/.netrc --secret
```

Options:

| Flag        | Short | Description                                                           |
|-------------|-------|-----------------------------------------------------------------------|
| `--dry-run` | `-n`  | Preview actions without modifying files                               |
| `--nolink`  |       | Add to repository without creating a symlink (adds to `.tildrignore`) |
| `--force`   | `-f`  | Replace an existing file of the target profile                       |
| `--quiet`   | `-q`  | Suppress output                                                       |
| `--profile` | `-p`  | Target profile, or `no-profile` for shared files (defaults to the active profile) |
| `--secret`  |       | Encrypt the files and keep their plaintext out of Git from the first commit |
| `--allow-secrets` |  | Add files that look like secrets without encrypting them           |

Behavior:

* Before anything is moved, Tildr checks the files for secrets: private keys, known tokens, and files such as `.env` or `.netrc`
* If such files are found in an interactive terminal, Tildr asks whether to cancel, add and encrypt them, or add them as they are
* Without a terminal, Tildr stops and changes nothing; use `--secret` to encrypt or `--allow-secrets` to add them as they are
* `--secret` also works on files that Tildr already manages and cannot be combined with `--nolink` or `--allow-secrets`
* If no path is passed, Tildr opens a file picker to select a file from `$HOME`
* Refuses `$HOME` itself, paths inside the repository, and a directory that contains the repository
* Checks all paths before moving the first one, so a refusal changes nothing
* Files are moved into the repository
* Symlinks are created at the original home path
* With `--nolink`, files are moved but no symlink is created, and an anchored, escaped pattern for that exact HOME path (for example `/.config/app01.json`) is added to `.tildrignore`
* Directories are traversed recursively
* Paths matched by `.tildrignore` are skipped
* Already-correct symlinks are skipped silently
* Existing sources in the target profile are preserved unless `--force` is used
* Adding to an inactive profile stores the variant but keeps `$HOME` aligned with the active profile
* If `git.auto_commit = true`, the repository is auto-committed after a successful run

---

### `tildr adopt`

Takes the version of a file from `$HOME` into the repository and links it again. Use it when a managed file is a regular file in `$HOME` and not a symlink, so that `tildr apply` would not replace it.

```sh
tildr adopt ~/.bashrc
tildr adopt ~/.config/nvim ~/.gitconfig
tildr adopt --all --dry-run
tildr adopt ~/.bashrc --force
```

Options:

| Flag        | Short | Description                                                    |
|-------------|-------|----------------------------------------------------------------|
| `--all`     |       | Adopt every managed file that is a regular file in `$HOME`     |
| `--dry-run` | `-n`  | Preview actions without modifying files                        |
| `--force`   | `-f`  | Replace the repository versions without asking                 |

Behavior:

* Works on the version that is effective for the active profile
* The `$HOME` version is moved into the repository and a symlink is created at its place
* Asks before replacing a repository version whose content differs; `--force` skips the question
* The replaced repository version stays in the Git history when it was committed; otherwise it goes to the trash
* Files that are already links are skipped; a link to another file of the repository is reported, and `tildr apply` corrects it
* If `git.auto_commit = true`, the operation is committed (`adopt <file>`); see `tildr undo`
* This is the opposite of `tildr apply --force`, which replaces the `$HOME` version with the repository version

---

### `tildr restore`

Moves managed files back from the repository into `$HOME` and removes the symlinks.

```sh
tildr restore ~/.bashrc
tildr restore ~/.config/nvim
tildr restore ~/.bashrc ~/.config/nvim/init.lua
tildr restore --all
```

Options:

| Flag        | Short| Description                                        |
|-------------|------|----------------------------------------------------|
| `--all`     | `-a` | Restore all files effective for the active profile |
| `--profile <NAME>` | `-p` | Resolve the target in a specific profile, or `no-profile` for shared files |
| `--dry-run` | `-n` | Preview changes                                    |
| `--force`   | `-f` | Skip confirmation prompts                          |
| `--quiet`   | `-q` | Suppress output                                    |

Behavior:

* Removes the HOME symlink that points to the repository file
* Refuses to overwrite a HOME path that holds a regular file, a directory, or a symlink that is not the managed link. It checks all files before moving the first, and changes nothing when it refuses
* With `--force`, replaces such paths: regular files and directories go to the trash, and other symlinks are removed
* Moves the real file back from the repository into `$HOME`
* Removes empty directories from the repository after restoration
* Directory targets and `--all` select active-profile variants with no-profile fallbacks
* Use `--profile <NAME>` to restore recursively from a specific profile instead
* Confirms before acting on a directory target unless `--force` is passed
* If no target is passed, Tildr opens an interactive picker
* Auto-commits the repository when `git.auto_commit = true`

---

### `tildr unlink`

Removes symlinks from `$HOME` without touching the repository content.

```sh
tildr unlink ~/.bashrc
tildr unlink ~/.config/nvim
tildr unlink ~/.bashrc ~/.config/nvim/init.lua
tildr unlink --all
```

Options:

| Flag        |Short | Description                                       |
|-------------|------|---------------------------------------------------|
| `--all`     | `-a` | Unlink all files effective for the active profile |
| `--profile <NAME>` | `-p` | Resolve the target in a specific profile, or `no-profile` for shared files |
| `--dry-run` | `-n` | Preview changes                                   |
| `--force`   | `-f` | Skip confirmation prompts                         |
| `--quiet`   | `-q` | Suppress output                                   |

Behavior:

* Only symlinks in `$HOME` that point into the repository are removed
* Symlinks that point elsewhere, and regular files, are kept; Tildr prints a warning for them
* Without `--profile`, a link to any variant in the repository is removed
* With `--profile <NAME>`, only the link to that variant is removed
* Repository files remain untouched
* Directory targets are expanded recursively using active-profile variants with no-profile fallbacks
* Use `--profile <NAME>` to operate recursively on a specific profile instead
* Confirms before acting on a directory target unless `--force` is passed
* Empty parent directories in `$HOME` are cleaned up when possible
* If no target is passed, Tildr opens an interactive picker

---

### `tildr del`

Deletes managed files from the repository and unlinks them from `$HOME`.

```sh
tildr del ~/.bashrc
tildr del ~/.config/nvim
tildr del --all
tildr del ~/.bashrc --purge
```

Options:

| Flag        |Short | Description                                   |
|-------------|------|-----------------------------------------------|
| `--all`     | `-a` | Delete all managed files                      |
| `--profile <NAME>` |      | Resolve the target in a specific profile, or `no-profile` for shared files |
| `--dry-run` | `-n` | Preview changes                               |
| `--force`   | `-f` | Skip confirmation prompts                     |
| `--purge`   | `-p` | Permanently delete instead of moving to trash |
| `--quiet`   | `-q` | Suppress output                               |

Behavior:

* Removes the symlink from `$HOME` only when it points to the deleted file
* Deletes the file from the repository
* With `--profile <NAME>`, deletes that variant only
* If another variant of the file remains, it is linked again in `$HOME`
* Removes the file from its groups
* Warns when the file is still a registered secret, and tells you to run `tildr secret rm`
* Default mode tries to send files to the system trash
* `--purge` permanently removes repository files without trash
* Confirms before acting on a directory target unless `--force` is passed
* If no target is passed, Tildr opens an interactive picker
* Auto-commits the repository when `git.auto_commit = true`

---

### `tildr mv`

Renames or moves a managed file inside the repository and updates its symlink in `$HOME`. Mirrors the behavior of the Linux `mv` command — rename and move are the same operation.

```sh
tildr mv .bashrc .bashrc_backup
tildr mv ~/.yarnrc ~/.yarnrc.bak
tildr mv $HOME/.yarnrc $HOME/.yarnrc.bak
tildr mv files/file.txt configs/file.txt
tildr mv
```

Options:

| Flag        | Short | Description                                    |
|-------------|-------|------------------------------------------------|
| `--dry-run` | `-n`  | Show what would be done without making changes |
| `--quiet`   | `-q`  | Suppress output                                |

Behavior:

* Renames or moves the file inside the repository
* Removes the old symlink from `$HOME`
* Creates a new symlink at the new path in `$HOME`
* Source and destination are logical `$HOME` paths; do not include `common/` or `profiles/<name>/`
* Removes empty source directories left in profile storage
* If the file is a registered secret, the registration and the encrypted bundle follow the new path
* `.bak` is a valid managed suffix; use `.tildrignore` when backup files should be excluded
* If the destination is a filename only (no directory), the original directory is preserved
* If no arguments are passed, Tildr opens an interactive picker to select the source, then prompts for the new path
* Auto-commits the repository when `git.auto_commit = true`

---

### `tildr edit`

Opens a managed file in the repository with the configured editor.

```sh
tildr edit .bashrc
tildr edit .bashrc --profile linux
tildr edit
```

Options:

| Flag        | Description                                    |
|-------------|------------------------------------------------|
| `--profile` | Edit the file from a specific profile variant  |

Behavior:

* If no target is passed, Tildr opens an interactive picker
* Editor resolution order: `$VISUAL`, then `$EDITOR`, then `nano`
* The variable may include arguments, such as `code --wait`
* Edits are made directly in the repository file; the symlink in `$HOME` reflects the change immediately
* If the content changed, the repository is auto-committed when `git.auto_commit = true`

You can open it with your preferred editor using the `EDITOR` environment variable like this:

```sh
EDITOR=vim tildr edit .bashrc
EDITOR="code --wait" tildr edit .bashrc
```

---

### `tildr cat`

Prints the content of a managed file from the repository.

```sh
tildr cat ~/.bashrc
tildr cat ~/.bashrc --profile linux
tildr cat ~/.config/nvim/init.lua --less
tildr cat config
tildr cat
```

Options:

| Flag        | Short | Description                                   |
|-------------|-------|-----------------------------------------------|
| `--less`    | `-l`  | Open output in a pager                        |
| `--profile` |       | Read the file from a specific profile variant |

Behavior:

* If no target is passed, Tildr opens an interactive picker
* The special target `config` resolves to the Tildr config file itself
* Use `--profile <NAME>` to read a variant without switching the active profile
* Binary files are written to the output unchanged
* When the output goes to a pipe that is closed early, such as `tildr cat ~/.bashrc | head -n 1`, Tildr ends without an error
* When `--less` is used, Tildr respects `$PAGER` and falls back to `less -RFX` on TTY output

You can use your preferred file viewers by using the PAGER environment variable like this:

```sh
PAGER=bat tildr cat --less
```

---

### `tildr suggest`

Scans `$HOME` for common dotfile patterns that could be managed by Tildr.

```sh
tildr suggest
tildr suggest --add
```

Options:

| Flag    | Description                                                              |
|---------|--------------------------------------------------------------------------|
| `--add` | Choose suggestions from a list (space selects, enter confirms) and add them. Needs a terminal |

Output example:

```text
Suggested files in $HOME:

  Shell:        .zshrc, .bash_profile
  Editor:       .config/nvim/init.lua
  Terminal:     .config/alacritty.toml
  Git:          .gitconfig
  Tools:        .tmux.conf

Run `tildr add <file>` to manage them, or `tildr suggest --add` to choose.
```

Behavior:

* Checks for common dotfile patterns (shell configs, editor configs, terminal emulators, git, etc.)
* Skips files already managed by Tildr
* Reports suggestions grouped by category
* Does not modify any files without `--add`; with `--add`, it adds the chosen files as `tildr add` does

---

### `tildr open`

Opens the Tildr repository in the configured or system file manager.

```sh
tildr open
```

Behavior:

* Launches the repository path in the configured file manager when `core.file_manager` is set
* Falls back to the system default file manager when `core.file_manager` is empty or unset
* Uses the system default: `xdg-open` on Linux and `open` on macOS

Example configuration:

```toml
[core]
file_manager = "nautilus"
```

---

## Inspect

### `tildr status`

Checks whether files effective for the active profile are linked correctly.
By default, `status` is a health check: it prints only problems and exits with
a non-zero status when any problem is found. Links that Tildr created whose
source left the repository are reported as `broken_symlink` (profile `-` in JSON).

```sh
tildr status
tildr status --all
tildr status --json
tildr status --counter
tildr status --less
```

Clean output example:

```text
✔ All 42 files linked correctly.

run: tildr list   (to see all tracked files)
```

Problem output example:

```text
✖ missing link (2)
  ~/.bashrc
  ~/.config/nvim/init.lua

⚠ not a symlink (1)
  ~/.gitconfig

-------------------------------
run: tildr apply
run: tildr adopt <file>   (keep the HOME version)
run: tildr apply --force  (use the repository version)
```

The last lines depend on the problems found: missing or broken links print `run: tildr apply`; regular files in place of links print the `adopt` and `apply --force` hints. With both kinds, all three lines are printed.

Use `--all` to show the full table, including correctly linked files:

```text
PROFILE     FILEPATH            STATUS
no profile  ~/.zshrc            ✔ linked
no profile  ~/Templates/main.sh  ✔ linked
linux       ~/.bashrc           ✔ linked
```

The `--all` table output always includes the `PROFILE` column. Without `--profile`,
Tildr checks the effective variant for each logical file. `FILEPATH` is the
home-relative path you can pass to commands such as `restore`, `unlink`, `cat`,
and `del`; use `list --source` or `source-path` to inspect repository source files.
Shared files stored in `common/` are shown as `no profile` in human-readable tables.

Options:

| Flag        | Short | Description                                                   |
|-------------|-------|---------------------------------------------------------------|
| `--all`     | `-a`  | Show all files, including correctly linked files              |
| `--json`    | `-j`  | Emit structured JSON output                                   |
| `--counter` | `-c`  | Print aggregated counters only                                |
| `--less`    | `-l`  | View the output in an interactive pager (`less -RFX`)         |

`--json` prints every status as JSON for machine-readable use. It prints `[]`
when there are no managed files, and it exits with a non-zero status when a
problem is found, unless `--all` is also passed.
`--counter` prints the summary counters and exits with status `0`.
`--all` shows the full table and exits with status `0`, even when problems are found.

Status values:

| Status           | Meaning                                                        |
|------------------|----------------------------------------------------------------|
| `linked`         | Symlink exists and points to the correct repository file       |
| `missing_link`   | Repository file exists but the home symlink is absent          |
| `broken_symlink` | A symlink exists but points to a wrong target                  |
| `not_a_symlink`  | A regular file or directory exists where the symlink should be |

The `--counter` mode prints a summary like:

```text
Managed: 12
Linked: 10
Missing: 1
Broken: 0
Not symlink: 1
```

---

### `tildr list`

Lists managed files as HOME paths.

```sh
tildr list
tildr list --long
tildr list --source
tildr list --tree
tildr list --less
tildr list --export ~/tildr-files.json
tildr list --import ~/tildr-files.json
```

Output example (default):

```text
PROFILE     FILEPATH
no profile  ~/.zshrc
no profile  ~/Templates/main.sh
linux       ~/.bashrc
```

Output example (`--long`):

```text
PROFILE     FILEPATH            TYPE  SIZE
no profile  ~/.zshrc            file  2.1 KB
no profile  ~/Templates/main.sh  file  892 B
linux       ~/.bashrc           file  3.4 KB
```

Output example (`--source`):

```text
PROFILE     PATH
no profile  ~/.dotfiles/common/.zshrc
linux       ~/.dotfiles/profiles/linux/.bashrc
```

Options:

| Flag | Short | Description |
|------|-------|-------------|
| `--tree` | `-t` | Show the repository as a directory tree. |
| `--long` | `-l` | Show profile, HOME path, type and file size for each entry. |
| `--source` |  | Show repository source paths instead of HOME paths. |
| `--less` |  | View the output in an interactive pager (uses `$PAGER` or `less -RFX`). |
| `--json` |  | Print the list as JSON. It cannot be combined with `--tree`, `--long`, `--source`, `--export` or `--import`. |
| `--export <FILE>` |  | Export the effective managed files as logical HOME-relative paths. With `--profile`, exports that profile's paths instead. |
| `--import <FILE>` |  | Import a previously exported JSON file and create symlinks using the current active profile. Correct links and regular-file conflicts are preserved; files without an effective source are reported as warnings. Older exports containing `common/` or `profiles/<name>/` paths remain supported. |

**Export JSON format:**

```json
{
  "version": 1,
  "files": [
    ".bashrc",
    ".config/starship.toml",
    ".config/nvim/init.lua"
  ]
}
```

Behavior:

* `FILEPATH` is always the HOME path, for example `~/.bashrc`
* `no profile` means the source file is stored in `common/`
* Commands that manipulate files should use the logical path: `tildr restore .bashrc`
* Use `--profile` to target a variant explicitly: `tildr restore .bashrc --profile linux`, `tildr del .bashrc --profile no-profile`, or `tildr cat .bashrc --profile linux`
* Use `tildr list --source` to inspect all repository source paths
* Use `tildr source-path <file>` to inspect the repository source path for one file
* Export files always contain logical paths and never expose the storage hierarchy
* Tree view prints the managed HOME path tree
* `.tildrignore` patterns and internally excluded files are not shown

---

### `tildr diff`

Shows the differences between the repository and `$HOME`, or between two profiles, as a unified diff. Lines with `-` come from the repository and lines with `+` come from `$HOME`.

```sh
tildr diff
tildr diff ~/.bashrc
tildr diff ~/.bashrc --profile work
tildr diff --profile work --profile personal
tildr diff --less
```

Options:

| Flag        | Short | Description                                                       |
|-------------|-------|-------------------------------------------------------------------|
| `--profile` | `-p`  | Variant to compare with `$HOME`; give it twice to compare two profiles |
| `--less`    |       | View the output in an interactive pager                           |

Behavior:

* Without a target, compares every managed file that is effective for the active profile
* With one `--profile`, compares that variant with `$HOME`
* With two `--profile` options, compares the variants of the first profile with those of the second, and lists the files that exist in only one of them as `Only in <profile>: ~/<file>`
* A target can be a file or a directory
* Needs Git installed
* Exits with status 0 even when there are differences
* Prints `No differences` when nothing differs

---

### `tildr why`

Explains which profile provides a file and why, for one `$HOME` path.

```sh
tildr why ~/.bashrc
tildr why ~/.bashrc --json
```

Options:

| Flag     | Description                  |
|----------|------------------------------|
| `--json` | Print the result as JSON     |

Behavior:

* Shows the active profile and the reason it is active, such as a `profile set` choice or a `profile match` rule
* Lists the places that Tildr checks, in order, with the state of each one: `active` (used), `shadowed` (exists but is not used), or `absent`
* Lists the inactive profiles that have a variant of the file
* Reports the `.tildrignore` pattern that excludes the file, if any
* Reports whether the file is a registered secret
* Reports the state of the file in `$HOME`: linked, missing link, not a symlink, linked to another file of the repository, or not in `$HOME`

---

### `tildr log`

Shows the Git history of the repository, or of one file given by its `$HOME` path.

```sh
tildr log
tildr log ~/.bashrc
tildr log ~/.bashrc --limit 5
tildr log ~/.bashrc --patch
tildr log --less
```

Options:

| Flag        | Short | Description                                          |
|-------------|-------|------------------------------------------------------|
| `--limit`   | `-n`  | Show at most this many commits (not a dry run)       |
| `--patch`   | `-p`  | Show the changes of each commit                      |
| `--less`    |       | View the output in an interactive pager              |

Behavior:

* A file's history covers the no-profile file and the variants of every profile
* Works for files that were deleted from the repository
* Fails when the repository is not under Git, or when a target has no history

---

### `tildr stats`

Shows statistics about managed files.

```sh
tildr stats
tildr stats --json
```

Output example:

```text
Managed files: 4
Total size: 9 B
Largest: .tmux.conf (3 B)
By extension: .lua (1), .conf (1)
```

Behavior:

* Counts total managed files
* Calculates total size of managed files in `$HOME`
* Shows the largest managed file
* Shows file extension distribution (top 6)

---

### `tildr doctor`

Runs a health check against the Tildr environment and reports any issues found.

```sh
tildr doctor
tildr doctor --fix
tildr doctor --json
```

Options:

| Flag     | Description                                                 |
|----------|-------------------------------------------------------------|
| `--fix`  | Repair missing, outdated and orphaned links before checking |
| `--json` | Print the result as JSON                                    |

`--fix` runs the same work as `tildr apply`. It never replaces regular files or directories in `$HOME`; conflicts are only reported. Hooks of the repository run when `--fix` changes links.

Checks performed:

| Check       | What is verified                                                                   |
|-------------|------------------------------------------------------------------------------------|
| Repository  | Repository directory exists                                                        |
| Config      | Config file exists at expected path                                                |
| Git         | Repository is a Git repo and the working tree has no pending or untracked changes  |
| Permissions | Repository and managed files are accessible                                        |
| Disk        | Repository total size                                                              |
| Symlinks    | Effective active-profile symlinks are correct; reports broken or missing links, regular files in place of links, and orphaned links |
| Secrets     | No plaintext archive is left in `.tildr/`, the encrypted bundle is current, and every registered file is in `$HOME` |

`doctor` exits with a non-zero status when it finds any issue.

Output example:

```text
Checking environment...

Repository    OK
Config        OK
Git           OK
Permissions   OK
Disk          OK (42.3 KB)
Symlinks      OK
Secrets       OK

✔ All checks passed
```

---

### `tildr source-path`

Prints the repository source path for one managed HOME file.

```sh
tildr source-path ~/.bash_profile
tildr source-path .bashrc --profile linux
```

Output example:

```text
~/.dotfiles/profiles/linux/.bash_profile
```

Options:

| Flag        | Description                                                   |
|-------------|---------------------------------------------------------------|
| `--profile` | Resolve the file from a specific profile variant              |

---

### `tildr repo path`

Prints the absolute path to the configured Tildr repository.

```sh
tildr repo path
```

Useful for shell automation and aliases:

```sh
alias tildr-repo='cd "$(tildr repo path)"'
```

After that, `tildr-repo` takes you directly to the repository.

---

## Apply and Repair

### `tildr apply`

Applies repository state into `$HOME` by creating or repairing symlinks.

```sh
tildr apply
tildr apply --check
tildr apply --dry-run
tildr apply --force --verbose
```

Options:

| Flag        | Short | Description                                                   |
|-------------|-------|---------------------------------------------------------------|
| `--check`   |       | Verify links without changing files; exits non-zero on issues |
| `--dry-run` | `-n`  | Preview actions                                               |
| `--verbose` | `-v`  | Include unchanged or skipped entries in output                |
| `--force`   | `-f`  | Replace conflicting regular files or directories in `$HOME` (they go to the trash) |
| `--quiet`   | `-q`  | Suppress output                                               |
| `--json`    |       | Print the result of `--check` as JSON (requires `--check`)    |
| `--no-hooks`|       | Do not run the hooks of the repository                        |

Behavior:

* Creates missing symlinks for all files effective for the active profile
* When links changed, runs the `apply` hooks of the repository in `$HOME` (see `tildr hook`); `--check`, `--dry-run` and `--no-hooks` do not run them
* Repairs broken or incorrect symlinks automatically
* Removes Tildr-owned symlinks for files that exist only in inactive profiles
* Removes the symlinks Tildr created whose source left the repository
* Skips regular files already present in `$HOME` unless `--force` is used
* With `--force`, replaced files and links are moved to the trash or removed; they are not deleted permanently
* With `--check`, only validates symlinks and reports missing, broken, conflicting, or unexpected HOME links, including orphaned links whose source left the repository
* Uses the repository as the source of truth
* Does not modify repository content

---

### `tildr prune`

Removes symlinks in `$HOME` that point into the repository when their file no longer exists.

```sh
tildr prune
tildr prune --dry-run
tildr prune --deep
```

Options:

| Flag        | Short | Description                                                  |
|-------------|-------|--------------------------------------------------------------|
| `--dry-run` | `-n`  | Show the links that would be removed                         |
| `--deep`    |       | Search the whole `$HOME`, not only the places used by managed files |

Behavior:

* By default, looks at the links that Tildr recorded, at the top level of `$HOME`, and in the directories of managed files
* `--deep` walks the whole `$HOME`, except the repository
* Removes only links that point into the repository and whose target is gone
* Never touches links to other places, or files that exist in the repository with another variant; use `tildr apply` for those

---

### `tildr clean`

Removes empty directories left inside profile storage.

```sh
tildr clean
tildr clean --dry-run
tildr clean --quiet
```

Options:

| Flag        | Short | Description                                      |
|-------------|-------|--------------------------------------------------|
| `--dry-run` | `-n`  | Preview directories that would be removed        |
| `--quiet`   | `-q`  | Suppress per-directory output                    |

Behavior:

* Removes empty directories under `common/` and `profiles/<name>/`
* Keeps structural directories such as `common/`, `profiles/`, and profile roots
* Does not remove files or symlinks
* Runs automatically after `tildr profile mv`

---

### `tildr undo`

Undoes the last committed Tildr operation with `git revert`, then relinks `$HOME`.

```sh
tildr undo
tildr undo --dry-run
tildr undo --force
```

Options:

| Flag        | Short | Description                                    |
|-------------|-------|------------------------------------------------|
| `--dry-run` | `-n`  | Show the operation that would be undone        |
| `--force`   | `-f`  | Undo without asking                            |

Behavior:

* Only operations that were committed count, so `git.auto_commit` must be enabled. `apply` and `unlink` do not create commits. `profile set` and `profile unset` normally do not either, because the choice is stored on this machine
* History is kept: the undo is a new commit, so it is safe after a push
* Running `tildr undo` again undoes the operation before it
* Undoing `add` returns the file to `$HOME`
* Refuses when the last commit was not made by Tildr (use `tildr git revert` for it), when it is the first commit of the repository, when it changed the encrypted secrets (use `tildr secret`), or when a file it affects has uncommitted changes

---

## Organize

### `tildr profile`

Manages profile variants for machine-specific dotfiles. This is the main workflow
for keeping one dotfiles repository while switching between machines,
distributions, jobs, or personal setups.

Files in `common/` are shared everywhere and are addressed as `no-profile` in
profile commands. A named profile such as `linux`, `work`, or `laptop` can
override any no-profile file. When you run
`tildr profile set <name>`, Tildr stores that profile as active and immediately
relinks `$HOME` so matching files point to `profiles/<name>/`, while everything
else keeps pointing to `common/`. The active profile is stored per machine in
`.tildr/local.json`, which Git ignores.

```sh
tildr profile create work --description "Work environment"
tildr profile add no-profile --files .bashrc .ssh/config --to work
tildr profile mv no-profile --to work                               # move all no-profile files to work
tildr profile mv no-profile -f .bashrc --to work                    # move .bashrc to work
tildr profile mv no-profile -f ~/.xinitrc --to work                 # HOME paths are accepted
tildr profile mv work --to no-profile                               # restore all from work to no-profile
tildr profile add work -f .bashrc --to personal                     # copy .bashrc between profiles
tildr profile rename                                                # interactive rename
tildr profile rename linux archlinux --description "Dotfiles Arch Linux"
tildr profile del work --dry-run
tildr profile del work
tildr profile list
tildr profile list --long
tildr profile list work --long
tildr profile list --less
tildr profile list --json
tildr profile set work                                          # activates and relinks $HOME
tildr profile set --auto                                        # follows the match rules again
tildr profile match work --host 'laptop*' --os linux            # rule: choose work on this machine
tildr profile match                                             # list the rules of every profile
tildr profile match work --clear                                # remove the rules of work
tildr profile current                                           # shows the active profile and why
tildr profile unset                                             # returns links to no-profile files
tildr profile migrate
tildr profile migrate --dry-run
```

Options:

| Subcommand                                      | Description                                                                                              |
|-------------------------------------------------|----------------------------------------------------------------------------------------------------------|
| `create <NAME> [--description <DESC>]`          | Create a new profile using one path-safe name (`"common"`, `"no-profile"`, and `"default"` are reserved) |
| `add <FROM> [-f <FILES>] --to <TO>`             | Copy files between no-profile files, profiles, or between profiles                                       |
| `mv <FROM> [-f <FILES>] --to <TO>`              | Move files between no-profile files, profiles, or between profiles                                       |
| `del <NAME> [-n] [-f]`                          | Delete a profile, restore orphans to `common/`, and trash variants that differ from `common/` (asks first) |
| `rename [<FROM>] [<TO>] [--description <DESC>]` | Rename a profile and optionally replace its description                                                  |
| `list [<NAME>] [--long] [--less]`               | List all available profiles                                                                              |
| `set <NAME>`                                    | Set the active profile on this machine and relink `$HOME` immediately                                    |
| `set --auto`                                    | Remove the choice of this machine and follow the match rules again                                       |
| `match [<NAME>] [--host <PATTERN>] [--os <NAME>] [--env <NAME[=VALUE]>] [--clear]` | Add a match rule to a profile in `profiles.json`; `--clear` removes its rules; without a name, list the rules |
| `unset`                                         | Unset the active profile and relink `$HOME` to no-profile files                                          |
| `current`                                       | Show the active profile and the reason it is active                                                      |
| `migrate [--dry-run]`                           | Move old repo-root dotfiles into `common/`                                                               |

List options:

| Option                      | Description                                        |
|-----------------------------|----------------------------------------------------|
| `--long`, `-l`              | Show the files in each profile                     |
| `--less`                    | Page the output through less                       |
| `--json`                    | Print the profiles as JSON; cannot be combined with `--long` or `--less` |
| `<NAME>`                    | Show only the specified profile                    |

File arguments for `profile add -f` and `profile mv -f` are logical HOME paths.
You can use `.bashrc`, `~/.bashrc`, `$HOME/.bashrc`, absolute paths inside
`$HOME`, paths relative to your current directory when you are inside `$HOME`,
or compatibility storage paths such as `common/.bashrc` and
`profiles/linux/.bashrc`.

`profile rename` can run fully interactively:

```text
Enter current profile name:
Enter new profile name:
Enter description:
```

When `--description` is omitted in CLI mode, the existing description is preserved.
In interactive mode, pressing Enter at the description prompt also preserves the
existing description.

#### Automatic Profile Selection

Rules in `.tildr/profiles.json` choose the profile of a machine without a manual
`profile set`. The rules are shared through the repository.

* `--host <PATTERN>` matches the host name; `*` and `?` are wildcards
* `--os <NAME>` matches the system (`linux`, `macos`) or the distribution ID (`arch`, `debian`, `fedora`)
* `--env <NAME[=VALUE]>` matches an environment variable, optionally with its value
* All conditions of one rule must hold. Run `profile match` again to add an alternative rule
* When several rules match, the rule with more conditions wins; then the profile name decides
* A choice made on this machine with `profile set <name>` or `profile unset` wins over the rules
* `profile set --auto` removes that choice and follows the rules again
* `profile current` shows the active profile and the reason it is active
* `profile match <name> --clear` removes every rule of the profile
* Changes to the rules are committed when `git.auto_commit = true`; `profile set --auto` does not create a commit

#### Active Profile

The active profile is a per-file override mechanism. When `tildr apply`, `tildr status`, or `tildr doctor` processes a managed file, the resolution works as follows:

1. Check if the file has a variant in the active profile
2. If yes, use the profile variant (`profiles/<name>/<file>`)
3. If no, fall back to the no-profile version (`common/<file>`)
4. If no shared no-profile version exists, fall back to legacy `profiles/common/<file>`
5. If no legacy shared version exists, fall back to legacy `profiles/default/<file>` or root files

Files that exist only in an inactive named profile are not linked until that profile is activated. For every effective logical path, the active profile determines which physical variant is used.

Example: if the active profile is `work` and it tracks `.bashrc` and `.ssh/config`:

* `~/.bashrc` → `profiles/work/.bashrc` (profile variant)
* `~/.ssh/config` → `profiles/work/.ssh/config` (profile variant)
* `~/.gitconfig` → `common/.gitconfig` (no-profile version, not in profile)

Switching profiles applies the new links right away:

```sh
tildr profile set work
# ~/.bashrc now points to profiles/work/.bashrc when that variant exists

tildr profile set personal
# ~/.bashrc now points to profiles/personal/.bashrc when that variant exists

tildr profile unset
# ~/.bashrc falls back to the no-profile source at common/.bashrc
```

#### Migration

Use `tildr profile migrate` when you have an older repository with dotfiles at
the repository root or in legacy `profiles/common/` and want to adopt the
profile layout. It moves shared dotfiles and directories into `common/`,
preserving their relative paths. It does not move Tildr internals or repository
control files such as `.tildr/`, `.git/`, `.github/`, `.gitignore`,
`.tildrignore`, or named profiles under `profiles/`.

Preview the migration first:

```sh
tildr profile migrate --dry-run
```

Example dry-run output:

```text
  Would migrate: ~/.bashrc -> common/.bashrc
  Would migrate: ~/.gitconfig -> common/.gitconfig
  Would migrate: ~/.config -> common/.config
  Would migrate: profiles/common/.zshrc -> common/.zshrc

Would migrate: 4 file(s) would be moved to common/ (dry run)
```

Then perform the migration:

```sh
tildr profile migrate
tildr profile list --long
tildr status
```

Before:

```text
~/.dotfiles/
  .bashrc
  .gitconfig
  .config/nvim/init.lua
  .tildr/
```

After:

```text
~/.dotfiles/
  .tildr/
  common/
    .bashrc
    .gitconfig
    .config/nvim/init.lua
  profiles/
```

Behavior:

* Profile definitions are stored in `.tildr/profiles.json` in the repository root
* The active profile of each machine is stored in `.tildr/local.json`, which is never committed. A profile chosen with `profile set` or `profile unset` on the machine wins. Otherwise a match rule that matches this machine decides. The `active` value that Tildr 0.3.3 or older wrote in `profiles.json` is used only when no rule matches
* `profile del` with `-n`/`--dry-run` shows what would happen and changes nothing
* `profile del` asks before it deletes variants that differ from the no-profile files, unless `-f`/`--force` is used. Those variants are moved to the trash. Variants that exist only in the profile are copied to `common/` first
* `no-profile` is the command argument for shared files stored in `common/`; `common` remains accepted for compatibility
* Legacy repositories with `profiles/common/` are still supported as a fallback
* `default` is only kept as a legacy compatibility fallback
* `add` copies files preserving the source; `mv` moves files atomically when possible
* Existing destination variants are skipped instead of overwritten
* `mv` removes empty source directories left after moving files
* Without `-f`, `add`/`mv` operate on all eligible files (orphans for `no-profile`, all tracked files for a profile)
* `del` removes the profile directory and restores orphaned files to `common/`
* `rename` supports empty profiles, renames the profile directory, updates the active profile name, and immediately repairs affected links
* `set` and `unset` immediately relink `$HOME` to the new effective profile
* `del` relinks `$HOME` after deletion, so removed active profiles fall back to no-profile files
* `apply` can be run manually to repair or reapply links using the active profile
* `status` uses the active profile to verify symlink targets match the expected variant
* `doctor` uses the active profile to check symlink integrity
* Files not in the active profile fall back to the no-profile version
* Only one profile can be active at a time
* Auto-commits changes to the repository

Example structure:

```sh
common/
  .bashrc                            # no-profile version
  .ssh/config                        # no-profile SSH config
profiles/
  work/
    .bashrc                          # work variant
    .ssh/config                      # work SSH config
  personal/
    .bashrc                          # personal variant
```

---

### `tildr group`

Manages named groups of managed files for batch operations.

```sh
tildr group list
tildr group create dev --files ~/.bashrc ~/.config/nvim
tildr group add dev --files ~/.tmux.conf
tildr group add term --files ~/.term
tildr group rm dev --files ~/.tmux.conf
tildr group rm term --files ~/.term
tildr group rename dev shell
tildr group delete dev
tildr group apply dev
tildr group unlink dev
```

Groups store logical HOME-relative paths. Existing `groups.json` entries using
legacy `common/`, `profiles/<name>/`, `~`, or `$HOME` paths are normalized when
loaded and saved in logical form on the next group mutation.

Options:

| Subcommand                        | Description                                                             |
|-----------------------------------|-------------------------------------------------------------------------|
| `create <NAME> --files <FILES>`   | Create a new group with the specified files or folders                  |
| `add <NAME> --files <FILES>`      | Add files or folders to an existing group                               |
| `rm <NAME> --files <FILES>`       | Remove files or folders from a group                                    |
| `rename [<FROM>] [<TO>]`          | Rename a group; prompts when names are omitted                          |
| `delete <NAME>`                   | Delete a group                                                          |
| `list`                            | List all groups and their files                                         |
| `apply <NAME>`                    | Create symlinks for all files in the group                              |
| `unlink <NAME>`                   | Remove symlinks for all files in the group                              |

Behavior:

* Groups are stored in `.tildr/groups.json` in the repository root
* Groups store logical `$HOME` paths, such as `~/.bashrc` or `~/.config/nvim/init.lua`
* `--files` accepts `$HOME` paths, `~`, `$HOME`, cwd-relative paths, `common/<path>`, and `profiles/<name>/<path>`
* `--files` accepts both files and folders; folders are expanded recursively
* `add` with a folder adds all files inside it (e.g. `--files .term` adds `.term/*.sh`, etc.)
* `rm` with a folder removes all entries that start with that path (e.g. `--files .term` removes `.term/behavior.sh`, `.term/colors.sh`, etc.)
* `rename` preserves the group's file list and only changes the group name
* When no `--files` is provided, `add` opens a file picker in the repository
* `apply` creates symlinks in `$HOME` for all files in the group
* `unlink` removes the symlinks from `$HOME` for all files in the group; it removes only symlinks that point into the repository, and other files are skipped and reported
* Group operations work on files already managed by Tildr

---

### `tildr exclude`

Manages patterns in `.tildrignore` without editing the file manually.

```sh
tildr exclude add '*.log'
tildr exclude add cache/
tildr exclude rm '*.log'
tildr exclude list
```

Options:

| Subcommand        | Description                                              |
|-------------------|----------------------------------------------------------|
| `add <PATTERN>`   | Add a gitignore-style pattern to `.tildrignore`          |
| `rm <PATTERN>`    | Remove the exact pattern from `.tildrignore`             |
| `list`            | Print all patterns in `.tildrignore`                     |

Behavior:

* Creates `.tildrignore` if it does not exist
* Duplicate patterns are ignored when adding
* Fails if the pattern is not found when removing
* Patterns use gitignore-style matching semantics
* Patterns match both the repository storage path (`common/.config/app`) and the logical HOME path (`.config/app`)
* Patterns added here prevent files from being discovered by `list`, `status`, and `apply`
* Does not remove existing symlinks — use `tildr unlink` for that

---

### `tildr hook`

Runs commands in `$HOME` after links change or after `tildr sync` pulls changes. Hooks are stored in `.tildr/hooks.json`, so they are versioned with the repository.

```sh
tildr hook add apply 'echo relinked'
tildr hook list
tildr hook rm 1
tildr hook approve
```

Subcommands:

| Subcommand                      | Description                                        |
|---------------------------------|----------------------------------------------------|
| `add <apply\|sync> <command>`   | Add a hook and approve it on this machine          |
| `list`                          | List the hooks and whether they are approved here  |
| `rm <number>`                   | Remove a hook by its number in `hook list`         |
| `approve [-f, --force]`         | Review the hooks of the repository and allow them; `-f` approves without asking |

Behavior:

* `apply` hooks run after links were created, changed or removed by `tildr apply`, and by other commands that relink `$HOME`, such as `undo` and `backup restore`
* `sync` hooks run after `tildr sync` pulls changes
* Commands run with `sh -c` in `$HOME`
* Environment: `TILDR_HOOK` is the event (`apply` or `sync`) and `TILDR_REPO` is the repository path
* Security: a hook that comes from a clone or from another machine does not run until `tildr hook approve` runs on this machine
* Approvals are stored outside the repository in `approved-hooks.json`, next to `config.toml`, with the exact command. A changed command needs a new approval
* A failing hook is a warning; it does not undo the operation
* `--no-hooks` on `tildr apply` and `tildr sync` skips the hooks
* `hook add` and `hook rm` create a commit when `git.auto_commit = true`

---

## Secrets

### `tildr secret`

Manages the files that are encrypted with GPG. The full procedure is in [Secret Management](/tildr/documentation/secret-management/).

```sh
tildr secret status
tildr secret status --verify
tildr secret status --json
```

| Subcommand | Description |
|------------|-------------|
| `add <FILE>` | Register a file as sensitive and encrypt it |
| `rm <FILE>` | Unregister a file and re-encrypt the bundle without it; the file in `$HOME` is kept |
| `list` | List the registered files |
| `status [--json] [--verify]` | Show the state of each registered file (see below) |
| `encrypt` | Re-encrypt all registered files into the bundle |
| `decrypt [-f, --force]` | Restore the registered files to `$HOME`; local files that differ are only replaced with `-f`, or after confirmation |

`status` shows, for each registered file, whether it is encrypted, changed after it was encrypted, not in `$HOME`, or not in the bundle. It compares dates and does not need the passphrase. `--verify` decrypts the bundle and compares the contents. It never shows the content of a file. It exits with a non-zero status when a file needs attention.

---

## Synchronize and Back Up

### `tildr sync`

Synchronizes the repository with its configured Git remote in both directions.

```sh
tildr sync
tildr sync --dry-run
tildr sync --force
```

Options:

| Flag        |Short | Description                                           |
|-------------|------|-------------------------------------------------------|
| `--dry-run` | `-n` | Preview pull / merge / push actions without executing |
| `--force`   | `-f` | Use `--force-with-lease` for the final `git push`     |
| `--quiet`   | `-q` | Suppress output                                       |
| `--no-hooks`|      | Do not run the hooks of the repository                |

Behavior:

* Uses the current branch dynamically
* Uses the branch tracking remote and upstream branch from Git config when an upstream exists
* Falls back to `[git] sync_remote` and `[git] sync_branch` when the branch has no upstream
* Uses the current local branch name when `git.sync_branch` is empty
* Stops with a configuration hint when there is no upstream and `git.sync_remote` is empty
* Auto-commits pending repository changes before syncing when `git.auto_commit = true`
* Uses the commit message `tildr: sync local changes` for automatic sync commits
* In `--dry-run` mode, reports whether it would auto-commit without staging or committing files
* Fetches from the tracked remote before deciding what to do
* If only local commits exist, pushes them
* If only remote commits exist, performs a fast-forward pull
* If both local and remote commits exist, simulates a merge first
* Reapplies the effective profile after pulls and merges so new, moved, or removed files are reconciled in `$HOME`
* Stops when Git has an unfinished operation, such as a merge, rebase, cherry-pick, or unresolved conflicts, and does not auto-commit in that case. Finish it with Git and run `tildr sync` again
* Works with an empty remote branch: all local commits are pushed
* On a merge conflict, the merge is undone and the message says how to resolve it
* Re-encrypts the secret bundle only when a registered file changed; with `--dry-run` nothing is re-encrypted
* Keeps the existing secret bundle when a registered file is missing from `$HOME`, and says how to restore it
* When a pull brings new secrets, asks in an interactive terminal whether to decrypt them now; otherwise it warns to run `tildr secret decrypt`
* Runs the `sync` hooks after a pull, unless `--no-hooks` is given (see `tildr hook`)
* Uses the saved Git availability from Tildr config instead of probing `PATH` on every run

Recommended configuration for repositories that do not configure a Git upstream locally:

```toml
[git]
auto_commit = true
sync_remote = "origin"
sync_branch = "main"
```

You can omit `sync_branch` when the remote branch has the same name as the current local branch:

```toml
[git]
sync_remote = "origin"
```

---

### `tildr git`

Runs Git commands inside the Tildr repository.

```sh
tildr git status
tildr git log --oneline
tildr git -- remote -v
tildr git push
```

Behavior:

* `tildr git status` without options keeps its short output: a success message when the repository is clean, and an informational message plus the normal `git status` output when there are changes. With options, such as `tildr git status --short`, the command is passed to Git
* Any other Git command is passed to Git in the repository, with its arguments
* Use `--` before arguments that Tildr could read as its own options, for example `tildr git -- remote -v`
* Keeps the exit code of Git, so scripts can rely on it
* Fails when the repository is not under Git

---

### `tildr backup`

Creates a compressed tarball backup of the repository.

```sh
tildr backup
tildr backup --output ~/my-backup.tar.gz
```

Options:

| Flag              | Description                                |
|-------------------|--------------------------------------------|
| `--output <FILE>` | Custom output path for the backup file     |

Behavior:

* Creates a `.tar.gz` archive of the entire repository
* Default output: `~/.dotfiles-backup-YYYY-MM-DD-HHMMSS.tar.gz` in `$HOME`
* The file is readable and writable only by its owner (mode `600`)
* Refuses an output path inside the repository
* Shows the backup file size after creation
* Warns when the repository has registered secrets, because the backup is not encrypted
* Requires `tar` to be installed on the system

#### `tildr backup list`

Lists the backups in `$HOME` (files named `.dotfiles-backup-*.tar.gz`), newest first.

#### `tildr backup restore`

```sh
tildr backup restore
tildr backup restore ~/.dotfiles-backup-2026-12-29-101500.tar.gz
tildr backup restore --to ~/restored
```

| Flag              | Short | Description                                                       |
|-------------------|-------|-------------------------------------------------------------------|
| `[file]`          |       | Backup file; defaults to the newest one in `$HOME`                |
| `--to <DIR>`      |       | Extract to this new directory instead of replacing the repository |
| `--force`         | `-f`  | Replace the repository without asking                             |

* Asks before replacing the repository; the current repository is kept as `<repository>-before-restore-<date>` next to it
* Relinks `$HOME` afterwards, and runs the `apply` hooks
* `--to` only extracts the backup into a new directory; nothing else changes

---

### `tildr snapshot`

Generates a reproducible bootstrap script from the current Tildr setup.

```sh
tildr snapshot > setup.sh
tildr snapshot --output ~/setup.sh
chmod +x setup.sh
./setup.sh
```

Options:

| Flag | Short | Description |
|------|-------|-------------|
| `--output <FILE>` |  | Custom output file path, written as an executable script (mode `755`). If omitted, prints to stdout. |

Behavior:

* Generates a shell script that reproduces the entire Tildr setup on a new machine
* Auto-detects the git remote URL for the clone step
* Checks prerequisites: tildr always, git only when Git operations are enabled, and gpg only when the encrypted bundle exists
* Selects the active profile of this machine with `tildr profile set`, because the active profile is local to each machine
* Preserves the configured repository location relative to `$HOME`
* Clones the repository or creates it if it doesn't exist
* Initializes or updates Tildr config to point at that exact destination
* Runs `tildr apply` to create symlinks
* Decrypts secrets if `.tildr/encrypted.gpg` exists
* Output is idempotent — safe to run multiple times
