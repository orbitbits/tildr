---
title: TILDR
section: 1
header: User Commands
footer: Tildr
date: 2026
---

# NAME

tildr — manage, reproduce, and control everything in your $HOME declaratively

# SYNOPSIS

**tildr** *\<command\>* \[*options*\] \[*target*\]

# DESCRIPTION

**Tildr** is a command-line tool that keeps the managed files of your HOME directory in a Git repository and links them back into HOME with symlinks. Each managed file has one real copy, in the repository, and one symlink in HOME. The repository is the source of truth; `apply` creates and repairs the links. Shared files (no profile) are stored in `common/`, and each profile variant is stored in `profiles/<name>/`.

Tildr manages files, not directories, as first-class objects. Directory operations are recursive and act on the files that are effective for the active profile under the selected path; `--profile` targets another variant explicitly.

# REPOSITORY MODEL

For every managed file:

1. The original file is moved from `$HOME` into the Tildr repository
2. A symlink is created at the original location in `$HOME`
3. Future reads and edits should happen against the repository-backed file

Files without a profile are stored under `common/`. Example:

```
$HOME/.config/nvim/init.lua                   -> symlink
$HOME/.dotfiles/common/.config/nvim/init.lua  -> real file
```

## Default Paths

**Default repository:**
:   `~/.dotfiles`

**Config file:**
:   `~/.config/tildr/config.toml`

**Internal directory:**
:   `~/.dotfiles/.tildr/`

If XDG config resolution is unavailable, Tildr falls back to `$HOME/.config/tildr/config.toml`.

## Filesystem Constraint

Tildr is designed to operate with the repository and managed files inside the same `$HOME` filesystem.

- The repository is required to live inside `$HOME`
- The repository cannot be `$HOME` itself
- Cross-disk repository layouts are not a supported workflow

This means Tildr is not intended for copying files to a repository stored on another disk or external mount. Keep the repository in `$HOME`.

# COMMANDS

The commands are grouped by task, in the same order as **tildr-commands(1)**. Each entry gives the usage and a short description.

## Setup

**tildr init** *[options]*
:   Initialize the Tildr repository and config file.

**tildr import** *\<url\>* *[options]*
:   Clone a remote dotfiles repository and apply it.

**tildr config** *\<get\|set\|path\>*
:   Read or change the settings in `config.toml`.

**tildr completions** *\<shell\>*
:   Generate shell completion scripts for bash, zsh, fish, powershell, or elvish.

**tildr info** *\<mode\>*
:   Display project metadata (credits or license).

## Manage Files

**tildr add** *\<path...\>* *[options]*
:   Add files or directories to the repository and replace them with symlinks. Secrets are detected first; `--secret` encrypts them.

**tildr adopt** *\<targets...\> \| --all* *[options]*
:   Move the `$HOME` version of a managed file into the repository and link it again.

**tildr restore** *[\<target...\>]* *[options]*
:   Move managed files back from the repository into `$HOME`.

**tildr unlink** *[\<target...\>]* *[options]*
:   Remove symlinks from `$HOME` without touching the repository.

**tildr del** *[\<target\>]* *[options]*
:   Delete managed files from the repository and unlink from `$HOME`.

**tildr mv** *[\<source\>]* *[\<dest\>]* *[options]*
:   Rename or move a managed file inside the repository.

**tildr edit** *[\<target\>]*
:   Open a managed file in the configured editor.

**tildr cat** *[\<target\>]* *[options]*
:   Print the content of a managed file.

**tildr suggest** *[--add]*
:   Scan `$HOME` for common dotfile patterns that could be managed. `--add` chooses suggestions from a list (space selects, enter confirms) and adds them; it needs a terminal.

**tildr open**
:   Open the repository in the configured file manager, or the system default.

## Inspect

**tildr status** *[options]*
:   Show link problems by default; use **--all** for the full status table. Exits non-zero when it finds a problem, except with **--all** or **--counter**.

**tildr list** *[options]*
:   List managed files as HOME paths; **--json** prints them as JSON.

**tildr diff** *[\<target\>]* *[options]*
:   Show a unified diff between the repository and `$HOME`, or between two profiles.

**tildr why** *\<target\>* *[--json]*
:   Explain the active profile and the storage place used for a file.

**tildr log** *[\<target\>]* *[options]*
:   Show the Git history of the repository or of one file.

**tildr stats** *[--json]*
:   Show statistics about managed files.

**tildr doctor** *[--fix] [--json]*
:   Run a health check against the Tildr environment. **--fix** repairs missing, outdated and orphaned links first; it never replaces user files.

**tildr source-path** *\<target\>*
:   Print the repository path that is used for a managed file.

**tildr repo path**
:   Print the path of the repository.

## Apply and Repair

**tildr apply** *[options]*
:   Create or repair symlinks from repository to `$HOME`.

**tildr prune** *[options]*
:   Remove links in `$HOME` that point into the repository whose file is gone.

**tildr clean** *[options]*
:   Remove empty directories left inside profile storage.

**tildr undo** *[options]*
:   Undo the last committed Tildr operation with `git revert`, then relink `$HOME`.

## Organize

**tildr profile** *\<mode\>*
:   Manage profile variants, the active profile and the match rules that choose it.

**tildr group** *\<mode\>*
:   Manage named groups of managed files for batch operations.

**tildr exclude** *\<mode\>*
:   Manage `.tildrignore` patterns (add, rm, list).

**tildr hook** *\<add\|list\|rm\|approve\>*
:   Manage the commands that run after `apply` or `sync`.

## Secrets

**tildr secret** *\<mode\>*
:   Manage encryption of sensitive files using GPG; `secret status` shows the state of each registered file.

## Synchronize and Back Up

**tildr sync** *[options]*
:   Synchronize the repository with its Git remote in both directions.

**tildr git** *\<command\>*
:   Run any Git command inside the Tildr repository. Use `--` before arguments that Tildr could read as options, for example `tildr git -- remote -v`.

**tildr backup** *[--output \<FILE\>]*
:   Create a compressed tarball backup of the repository. **backup list** lists the backups in `$HOME`; **backup restore** replaces the repository with a backup and relinks `$HOME`.

**tildr snapshot** *[options]*
:   Generate a reproducible bootstrap script from the current setup.

# INTERACTIVE BEHAVIOR

When a target is omitted, the following commands open an interactive file picker:

- `add` (picks from `$HOME` instead of the repository)
- `cat`
- `edit`
- `unlink`
- `restore`
- `del`
- `mv`

When the number of managed files exceeds `core.search_threshold` (default: `15`), the picker shows a search step first. Type a fragment to filter the list by fuzzy match, or press enter to skip filtering.

# TYPICAL WORKFLOW

Initial setup:

```sh
tildr init
tildr suggest --add
tildr add .bashrc
tildr status
tildr doctor
tildr backup
```

Daily operations:

```sh
tildr apply
tildr status
tildr diff .bashrc
tildr sync
```

Recovery:

```sh
tildr adopt .bashrc      # the HOME version becomes the repository version
tildr undo               # reverts the last committed operation, keeps history
tildr restore .bashrc
```

Profiles and match rules:

```sh
tildr profile create work --description "Work laptop"
tildr profile match work --host 'work-*'
tildr profile set --auto
tildr profile current
```

Secrets:

```sh
tildr add ~/.netrc --secret
tildr secret status
tildr sync
```

Bootstrap on a new machine:

```sh
tildr snapshot > setup.sh
chmod +x setup.sh
./setup.sh
```

# SHELL ALIASES

A child process cannot change the parent shell's working directory, so `tildr repo cd` is not possible. Use `tildr repo path` with aliases instead:

```sh
# Add to ~/.bashrc or ~/.zshrc
alias tcd='cd "$(tildr repo path)"'
alias tstatus='tildr status --counter'
alias tapply='tildr apply'
alias tsync='tildr sync'
```

See **tildr-commands(1)** for the full `tildr repo path` documentation.

# OPERATIONAL NOTES

- Tildr is designed for home-directory management on Linux and macOS
- The repository must stay inside `$HOME`
- Relative paths follow the PATH INPUT rule of **tildr-commands(1)**
- Directory operations are recursive over effective active-profile variants under that path
- `apply` does not overwrite conflicting regular files unless `--force` is provided
- `unlink` removes only symlinks that point into the repository, never repository content
- `restore` refuses to overwrite a HOME file that is not the managed link, unless `--force` is used
- `restore` physically moves the real file back out of the repository
- `del` removes repository content; use `--purge` for permanent deletion, otherwise files go to trash
- `git.auto_commit` affects mutating repository commands and lets `sync` commit pending changes before syncing — not `apply`, `unlink`, `git`, or read-only commands
- `tildr sync` uses the Git upstream when available, otherwise it falls back to `git.sync_remote` and `git.sync_branch`
- `git.enable = false` skips auto-commit and `git init`, and stops `tildr sync`; `tildr git` still runs Git commands in the repository
- `tildr secret` requires `gpg` to be installed and available in `PATH`
- Sensitive files registered with `tildr secret add` are removed from Git tracking; only the encrypted bundle is committed
- `crypto.mode` controls whether symmetric (passphrase) or asymmetric (key pair) GPG encryption is used
- In asymmetric mode, `crypto.gpg_key` is saved automatically after interactive key selection on first use
- `core.color = false` disables all colored output; `NO_COLOR` environment variable is also respected
- The `--less` flag is available on `status`, `list`, `cat`, `diff`, `log` and `profile list` for interactive pager output
- `.tildrignore` patterns prevent files from being discovered by `list`, `status`, and `apply`

# ENVIRONMENT VARIABLES

**VISUAL**
:   Editor used by `tildr edit`. Checked first. The variable may include arguments, such as `code --wait`.

**EDITOR**
:   Editor used by `tildr edit` if `$VISUAL` is not set. Falls back to `nano`.

**PAGER**
:   Pager used by every command that accepts `--less`. Falls back to `less -RFX`.

**NO_COLOR**
:   When set, disables all colored output regardless of `core.color` config.

**TILDR_HOOK**
:   Set by Tildr for the hooks it runs. It holds the event (`apply` or `sync`). While it is set, Tildr does not start further hooks, so a hook that calls Tildr does not trigger a loop.

**TILDR_REPO**
:   Set by Tildr for the hooks it runs. It holds the repository path.

# FILES

**~/.config/tildr/config.toml**
:   User configuration file. Created by `tildr init`.

**~/.config/tildr/approved-hooks.json**
:   Hooks approved on this machine, with their exact commands. Kept outside the repository.

**~/.dotfiles/**
:   Default repository location. Created by `tildr init`.

**~/.dotfiles/.tildr/**
:   Internal Tildr directory containing encrypted-items, encrypted.gpg, groups.json, hooks.json, profiles.json, and local.json (this machine's profile choice and links, not committed).

**~/.dotfiles/.tildrignore**
:   User-defined ignore patterns used by Tildr. Git does not read it.

# EXIT STATUS

**0**
:   Success.

**1**
:   Error (missing repository, invalid config, file not found, failed operation).

**2**
:   Usage error (invalid arguments, unknown command).

**Non-zero on findings**
:   `tildr status` (not with `--all` or `--counter`), `tildr apply --check`, `tildr doctor` and `tildr secret status` exit non-zero when they find a problem. `tildr diff` exits with 0 even when files differ.

**tildr git**
:   Returns the exit code of Git.

# SEE ALSO

**tildr-commands(1)**, **tildr-config(1)**, **tildr-security(1)**, **tildr-plugins(1)**

# AUTHORS

Maintained by the Tildr contributors.
Source code and issue tracker: <https://github.com/orbitbits/tildr>
