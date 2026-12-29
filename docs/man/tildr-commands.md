---
title: TILDR-COMMANDS
section: 1
header: User Commands
footer: Tildr
date: 2026
---

# NAME

tildr-commands — command reference for Tildr

# SYNOPSIS

**tildr** *\<command\>* \[*options*\] \[*target*\]

# DESCRIPTION

This page documents all commands available in **tildr(1)**.

The **add**, **restore**, and **unlink** commands accept multiple file parameters simultaneously:

```sh
tildr add .config/nvim/init.vim .config/nvim/lua/plugins.lua
tildr restore .config/nvim/init.vim .config/nvim/lua/plugins.lua
```

If a path contains spaces, use single or double quotes:

```sh
tildr unlink '.config/my app/config.toml' .config/nvim/init.vim
```

# PATH INPUT

A path argument is resolved in this order: `~`, `$HOME` and absolute paths are used as they are; a relative path that starts with `./` or `../`, or that already exists, is taken from the current directory when that directory is inside `$HOME`; any other relative path is taken from `$HOME`. Paths outside `$HOME` are refused.

```sh
tildr add .config/starship.toml
tildr add ~/.config/starship.toml
tildr add $HOME/.config/starship.toml
```

# COMMANDS

The commands are grouped by task in the following sections: setup, manage files, inspect, apply and repair, organize, secrets, and synchronize and back up.

# SETUP

## tildr init

Initializes the Tildr repository and writes the user configuration file.

```sh
tildr init
tildr init --repo ~/.dotfiles-work
tildr init --no-git
tildr init --force
```

**Options:**

**-r**, **--repo** *\<PATH\>*
:   Repository path, which must be inside `$HOME`.

**--no-git**
:   Skip `git init`.

**-f**, **--force**
:   Reinitialize even if config already exists.

**-q**, **--quiet**
:   Suppress output.

**Behavior:**

- Creates the repository directory
- Writes `~/.config/tildr/config.toml`
- Detects whether Git is available in `PATH`
- Writes `[git].available` to the config
- Initializes a Git repository only when Git is available and `--no-git` is not used
- Refuses `$HOME` itself as the repository root
- Refuses repositories outside `$HOME`
- Without `--repo`, keeps the repository already set in the configuration (`~/.dotfiles` by default)
- If already initialized and `--force` is not passed, refreshes the saved Git availability state

## tildr import

Clone a remote dotfiles repository and apply it.

```sh
tildr import <URL> [DEST]
tildr import https://github.com/user/dotfiles
tildr import https://github.com/user/dotfiles ~/.dotfiles
tildr import https://github.com/user/dotfiles --force
```

**Arguments:**

**URL**
:   Git repository URL to clone.

**DEST**
:   Optional local destination path (default: `~/.dotfiles`).

**Options:**

**-f**, **--force**
:   Overwrite existing `config.toml` if it points to a different repo.

**-n**, **--dry-run**
:   Show what would be done without making changes.

**-q**, **--quiet**
:   Suppress output.

**Behavior:**

- Clones the Git repository to the specified destination (or `~/.dotfiles`)
- Creates or updates `~/.config/tildr/config.toml` with the repository path
- Runs `apply` automatically to establish symlinks
- Destination must be inside `$HOME`
- Refuses to overwrite a config pointing to a different repository unless `--force` is used
- If a `.tildr/encrypted.gpg` bundle is present, decrypts sensitive files after cloning

## tildr config

Reads and changes the settings of `config.toml`.

```sh
tildr config get
tildr config get git.auto_commit
tildr config set git.auto_commit true
tildr config path
```

**Subcommands:**

**get** *[key]*
:   Show one setting, or all of them.

**set** *\<key\> \<value\>*
:   Change a setting. The value is validated.

**path**
:   Print the path of `config.toml`.

**Behavior:**

- Works before `tildr init`
- Booleans accept `true` or `false`; `crypto.mode` accepts `symmetric` or `asymmetric`
- An empty value clears `git.enable`, `core.file_manager`, `git.sync_remote`, `git.sync_branch` and `crypto.gpg_key`
- `set` rewrites `config.toml`, so comments in the file are lost

## tildr completions

Generate shell completion scripts for various shells.

```sh
tildr completions bash
tildr completions zsh
tildr completions fish
```

**Argument:**

The shell to generate completions for: `bash`, `zsh`, `fish`, `powershell`, or `elvish`.

The `bash`, `zsh` and `fish` scripts complete managed files, profiles and groups. Regenerate and reinstall the script after each update of Tildr.

**Installation:**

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

Then install completions:

```sh
tildr completions zsh > ~/.zfunc/_tildr
```

Finally, restart your shell or run `exec zsh` for changes to take effect.

**Fish:**

```sh
tildr completions fish > ~/.config/fish/completions/tildr.fish
```

**Behavior:**

- Generates and outputs shell-specific completion scripts
- No interactive installation — output is printed to stdout for you to redirect or pipe
- Each shell has its own completion script format and installation location

## tildr info

Displays project metadata.

```sh
tildr info credits
tildr info license
```

**Modes:**

`credits`
:   Build metadata, repository URL, license, commit hash, maintainer, homepage.

`license`
:   Installed license text, opened through a pager when available.

# MANAGE FILES

## tildr add

Adds a file or a directory tree from `$HOME` into the repository and replaces each file with a symlink.

```sh
tildr add .bashrc
tildr add .config/nvim
tildr add ~/.config/starship.toml
tildr add $HOME/.config/starship.toml
tildr add .config/nvim/init.lua --dry-run
tildr add .bashrc .config/nvim/init.lua
tildr add .config/app01.json --nolink
tildr add ~/.netrc --secret
```

**Options:**

**-n**, **--dry-run**
:   Preview actions without modifying files.

**--nolink**
:   Add to repository without creating a symlink. The file is added to `.tildrignore` automatically.

**-p**, **--profile** *\<NAME\>*
:   Target profile, or `no-profile` for shared files. Defaults to the active profile.

**--secret**
:   Encrypt the files and keep their plaintext out of Git from the first commit. Also works on files that are already managed. Cannot be combined with `--nolink` or `--allow-secrets`.

**--allow-secrets**
:   Add files that look like secrets without encrypting them.

**-f**, **--force**
:   Replace an existing file of the target profile.

**Secret detection:** before anything is moved, `tildr add` looks for private keys, known tokens and files such as `.env` or `.netrc`. In a terminal it asks whether to cancel, add and encrypt them, or add them as they are. Without a terminal it stops and changes nothing.

**-q**, **--quiet**
:   Suppress output.

**Behavior:**

- If no path is passed, Tildr opens a file picker to select a file from `$HOME`
- Refuses `$HOME` itself, paths inside the repository, and a directory that contains the repository
- Checks all paths before moving the first one, so a refusal changes nothing
- Files are moved into the repository
- Symlinks are created at the original home path
- With `--nolink`, files are moved but no symlink is created, and an anchored, escaped pattern for that exact HOME path (for example `/.config/app01.json`) is added to `.tildrignore`
- Directories are traversed recursively
- Paths matched by `.tildrignore` are skipped
- Already-correct symlinks are skipped silently
- Existing sources in the target profile are preserved unless `--force` is used
- Adding to an inactive profile stores the variant but keeps `$HOME` aligned with the active profile
- If `git.auto_commit = true`, the repository is auto-committed after a successful run

## tildr adopt

Moves the HOME version of a managed file into the repository and links it again. Use it when a managed file is a regular file in HOME and not a symlink.

```sh
tildr adopt ~/.bashrc
tildr adopt --all --dry-run
tildr adopt ~/.bashrc --force
```

**Options:**

**--all**
:   Adopt every managed file that is a regular file in HOME.

**-n**, **--dry-run**
:   Preview the actions without modifying files.

**-f**, **--force**
:   Replace the repository versions without asking.

**Behavior:**

- Works on the version effective for the active profile
- Asks before replacing a repository version whose content differs
- The replaced repository version stays in the Git history when it was committed; otherwise it goes to the trash
- Files that are already links are skipped; a link to another file of the repository is reported, and `tildr apply` corrects it
- Opposite of `tildr apply --force`
- Creates a commit when `git.auto_commit` is enabled

## tildr restore

Moves managed files back from the repository into `$HOME` and removes the symlinks.

```sh
tildr restore .bashrc
tildr restore .config/nvim
tildr restore .bashrc .config/nvim/init.lua
tildr restore --all
```

**Options:**

**-a**, **--all**
:   Restore all files effective for the active profile.

**-p**, **--profile** *\<NAME\>*
:   Resolve the target in a specific profile, or `no-profile` for shared files.

**-n**, **--dry-run**
:   Preview changes.

**-f**, **--force**
:   Skip confirmation prompts.

**-q**, **--quiet**
:   Suppress output.

**Behavior:**

- Removes the HOME symlink that points to the repository file
- Refuses to overwrite a HOME path that holds a regular file, a directory, or a symlink that is not the managed link. It checks all files before moving the first, and changes nothing when it refuses
- With `--force`, replaces such paths: regular files and directories go to the trash, and other symlinks are removed
- Moves the real file back from the repository into `$HOME`
- Removes empty directories from the repository after restoration
- Directory targets and `--all` select active-profile variants with no-profile fallbacks
- Use `--profile <NAME>` to restore recursively from a specific profile instead
- Confirms before acting on a directory target unless `--force` is passed
- If no target is passed, Tildr opens an interactive picker
- Auto-commits the repository when `git.auto_commit = true`

## tildr unlink

Removes symlinks from `$HOME` without touching the repository content.

```sh
tildr unlink .bashrc
tildr unlink .config/nvim
tildr unlink .bashrc .config/nvim/init.lua
tildr unlink --all
```

**Options:**

**-a**, **--all**
:   Unlink all files effective for the active profile.

**-p**, **--profile** *\<NAME\>*
:   Resolve the target in a specific profile, or `no-profile` for shared files.

**-n**, **--dry-run**
:   Preview changes.

**-f**, **--force**
:   Skip confirmation prompts.

**-q**, **--quiet**
:   Suppress output.

**Behavior:**

- Only symlinks in `$HOME` that point into the repository are removed
- Symlinks that point elsewhere, and regular files, are kept; Tildr prints a warning for them
- Without `--profile`, a link to any variant in the repository is removed
- With `--profile <NAME>`, only the link to that variant is removed
- Repository files remain untouched
- Directory targets are expanded recursively using active-profile variants with no-profile fallbacks
- Use `--profile <NAME>` to operate recursively on a specific profile instead
- Confirms before acting on a directory target unless `--force` is passed
- Empty parent directories in `$HOME` are cleaned up when possible
- If no target is passed, Tildr opens an interactive picker

## tildr del

Deletes managed files from the repository and unlinks them from `$HOME`.

```sh
tildr del .bashrc
tildr del .config/nvim
tildr del --all
tildr del .bashrc --purge
```

**Options:**

**-a**, **--all**
:   Delete all managed files.

**--profile** *\<NAME\>*
:   Resolve the target in a specific profile, or `no-profile` for shared files.

**-n**, **--dry-run**
:   Preview changes.

**-f**, **--force**
:   Skip confirmation prompts.

**-p**, **--purge**
:   Permanently delete instead of moving to trash.

**-q**, **--quiet**
:   Suppress output.

**Behavior:**

- Removes the symlink from `$HOME` only when it points to the deleted file
- Deletes the file from the repository
- With `--profile <NAME>`, deletes that variant only
- If another variant of the file remains, it is linked again in `$HOME`
- Removes the file from its groups
- Warns when the file is still a registered secret, and tells you to run `tildr secret rm`
- Default mode tries to send files to the system trash
- `--purge` permanently removes repository files without trash
- Confirms before acting on a directory target unless `--force` is passed
- If no target is passed, Tildr opens an interactive picker
- Auto-commits the repository when `git.auto_commit = true`

## tildr mv

Renames or moves a managed file inside the repository and updates its symlink in `$HOME`. Mirrors the behavior of the Linux `mv` command — rename and move are the same operation.

```sh
tildr mv .bashrc .bashrc_backup
tildr mv ~/.yarnrc ~/.yarnrc.bak
tildr mv $HOME/.yarnrc $HOME/.yarnrc.bak
tildr mv files/file.txt configs/file.txt
tildr mv
```

**Options:**

**-n**, **--dry-run**
:   Show what would be done without making changes.

**-q**, **--quiet**
:   Suppress output.

**Behavior:**

- Renames or moves the file inside the repository
- Removes the old symlink from `$HOME`
- Creates a new symlink at the new path in `$HOME`
- Source and destination are logical `$HOME` paths; do not include `common/` or `profiles/<name>/`
- Removes empty source directories left in profile storage
- If the file is a registered secret, the registration and the encrypted bundle follow the new path
- `.bak` is a valid managed suffix; use `.tildrignore` when backup files should be excluded
- If the destination is a filename only (no directory), the original directory is preserved
- If no arguments are passed, Tildr opens an interactive picker to select the source, then prompts for the new path
- Auto-commits the repository when `git.auto_commit = true`

## tildr edit

Opens a managed file in the repository with the configured editor.

```sh
tildr edit .bashrc
tildr edit .bashrc --profile linux
tildr edit
```

You can open it with your preferred editor using the `EDITOR` environment variable like this:

```sh
EDITOR=vim tildr edit .bashrc
```

**Options:**

**--profile** *\<NAME\>*
:   Edit the file from a specific profile variant.

**Behavior:**

- If no target is passed, Tildr opens an interactive picker
- Editor resolution order: `$VISUAL`, then `$EDITOR`, then `nano`
- The variable may include arguments, such as `code --wait`
- Edits are made directly in the repository file; the symlink in `$HOME` reflects the change immediately
- If the content changed, the repository is auto-committed when `git.auto_commit = true`

## tildr cat

Prints the content of a managed file from the repository.

```sh
tildr cat .bashrc
tildr cat .bashrc --profile linux
tildr cat .config/nvim/init.lua --less
tildr cat config
tildr cat
```

You can use your preferred file viewers by using the PAGER environment variable like this:

```sh
PAGER=bat tildr cat --less
```

**Options:**

**--less**
:   Open output in a pager.

**--profile** *\<NAME\>*
:   Read the file from a specific profile variant.

**Behavior:**

- If no target is passed, Tildr opens an interactive picker
- The special target `config` resolves to the Tildr config file itself
- Use `--profile <NAME>` to read a variant without switching the active profile
- Binary files are written to the output unchanged
- When the output goes to a pipe that is closed early, such as `tildr cat ~/.bashrc | head -n 1`, Tildr ends without an error
- When `--less` is used, Tildr respects `$PAGER` and falls back to `less -RFX` on TTY output

## tildr suggest

Scans `$HOME` for common dotfile patterns that could be managed by Tildr.

```sh
tildr suggest
```

**Output example:**

```text
Suggested files in $HOME:

  Shell:        .zshrc, .bash_profile
  Editor:       .config/nvim/init.lua
  Terminal:     .config/alacritty.toml
  Git:          .gitconfig
  Tools:        .tmux.conf

Run `tildr add <file>` to manage them, or `tildr suggest --add` to choose.
```

**--add**
:   Choose suggestions from a list (space selects, enter confirms) and add them. Needs a terminal.

**Behavior:**

- Checks for common dotfile patterns (shell configs, editor configs, terminal emulators, git, etc.)
- Skips files already managed by Tildr
- Reports suggestions grouped by category
- Does not modify any files without `--add`; with `--add`, it adds the chosen files as `tildr add` does

## tildr open

Opens the Tildr repository in the configured or system file manager.

```sh
tildr open
```

**Behavior:**

- Launches the repository path in the configured file manager when `core.file_manager` is set
- Falls back to the system default file manager when `core.file_manager` is empty or unset
- Uses the system default: `xdg-open` on Linux and `open` on macOS

Example configuration:

```toml
[core]
file_manager = "nautilus"
```

# INSPECT

## tildr status

Checks whether files effective for the active profile are linked correctly.
By default, **status** is a health check: it prints only problems and exits with
a non-zero status when any problem is found. Links that Tildr created whose source
left the repository are reported as `broken_symlink` (profile `-` in JSON).

```sh
tildr status
tildr status --all
tildr status --json
tildr status --counter
tildr status --less
```

**Clean output example:**

```text
✔ All 42 files linked correctly.

run: tildr list   (to see all tracked files)
```

**Problem output example:**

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

Use **--all** to show the full table, including correctly linked files:

```text
PROFILE     FILEPATH            STATUS
no profile  ~/.zshrc            ✔ linked
no profile  ~/Templates/main.sh  ✔ linked
linux       ~/.bashrc           ✔ linked
```

The **--all** table output always includes the `PROFILE` column. Without `--profile`,
Tildr checks the effective variant for each logical file. `FILEPATH` is the
home-relative path you can pass to commands such as `restore`, `unlink`, `cat`,
and `del`; use `list --source` or `source-path` to inspect repository source files.
Shared files stored in `common/` are shown as `no profile` in human-readable tables.

**Options:**

**-a**, **--all**
:   Show all files, including correctly linked files.

**-j**, **--json**
:   Emit structured JSON output.

**-c**, **--counter**
:   Print aggregated counters only.

**-l**, **--less**
:   View the output in an interactive pager (uses `$PAGER` or `less -RFX`).

**--json** prints every status as JSON for machine-readable use. It prints `[]` when
there are no managed files, and it exits with a non-zero status when a problem is
found, unless **--all** is also passed.
**--counter** prints the summary counters and exits with status `0`.
**--all** shows the full table and exits with status `0`, even when problems are found.

**Status values:**

`linked`
:   Symlink exists and points to the correct repository file.

`missing_link`
:   Repository file exists but the home symlink is absent.

`broken_symlink`
:   A symlink exists but points to a wrong target.

`not_a_symlink`
:   A regular file or directory exists where the symlink should be.

The **--counter** mode prints a summary:

```text
Managed: 12
Linked: 10
Missing: 1
Broken: 0
Not symlink: 1
```

## tildr list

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

**--json**
:   Print the list as JSON. It cannot be combined with `--tree`, `--long`, `--source`, `--export` or `--import`.

**Output example (default):**

```text
PROFILE     FILEPATH
no profile  ~/.zshrc
no profile  ~/Templates/main.sh
linux       ~/.bashrc
```

**Output example (`--long`):**

```text
PROFILE     FILEPATH            TYPE  SIZE
no profile  ~/.zshrc            file  2.1 KB
no profile  ~/Templates/main.sh  file  892 B
linux       ~/.bashrc           file  3.4 KB
```

**Output example (`--source`):**

```text
PROFILE     PATH
no profile  ~/.dotfiles/common/.zshrc
linux       ~/.dotfiles/profiles/linux/.bashrc
```

**Options:**

**-t**, **--tree**
:   Show the repository as a directory tree.

**-l**, **--long**
:   Show profile, HOME path, type and file size for each entry.

**--source**
:   Show repository source paths instead of HOME paths.

**--less**
:   View the output in an interactive pager (uses `$PAGER` or `less -RFX`).

**--export** *\<FILE\>*
:   Export the effective managed files as logical HOME-relative paths. With `--profile`, exports that profile's paths instead.

**--import** *\<FILE\>*
:   Import a previously exported JSON file and create symlinks using the current active profile. Correct links and regular-file conflicts are preserved; files without an effective source are reported as warnings. Older exports containing `common/` or `profiles/<name>/` paths remain supported.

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

**Notes:**

- `FILEPATH` is always the HOME path, for example `~/.bashrc`
- `no profile` means the source file is stored in `common/`
- Commands that manipulate files should use the logical path: `tildr restore .bashrc`
- Use `--profile` to target a variant explicitly: `tildr restore .bashrc --profile linux`, `tildr del .bashrc --profile no-profile`, or `tildr cat .bashrc --profile linux`
- Use `tildr list --source` to inspect all repository source paths
- Use `tildr source-path <file>` to inspect the repository source path for one file
- Export files always contain logical paths and never expose the storage hierarchy
- Tree view prints the managed HOME path tree
- `.tildrignore` patterns and internally excluded files are not shown
- Export creates a portable snapshot of managed files for use on other machines
- Import creates parent directories in `$HOME` as needed and skips files already correctly linked

## tildr diff

Shows a unified diff between the repository and HOME. Lines with `-` come from the repository, lines with `+` from HOME.

```sh
tildr diff
tildr diff ~/.bashrc
tildr diff ~/.bashrc --profile work
tildr diff --profile work --profile personal
```

**Options:**

**-p**, **--profile** *\<NAME\>*
:   Variant to compare with HOME. Give it twice to compare two profiles; files that exist in only one of them are listed as `Only in`.

**--less**
:   View the output in an interactive pager.

**Behavior:**

- Without a target, compares every managed file effective for the active profile
- Needs Git installed
- Exits with status 0 even when there are differences
- Prints `No differences` when nothing differs

## tildr why

Explains which profile provides a file and why.

```sh
tildr why ~/.bashrc
tildr why ~/.bashrc --json
```

**Options:**

**--json**
:   Print the result as JSON.

**Behavior:**

- Shows the active profile and the reason it is active
- Lists the places that Tildr checks, in order: `active`, `shadowed` or `absent`
- Lists the inactive profiles that have a variant of the file
- Reports the `.tildrignore` pattern that excludes the file, if any, and whether it is a registered secret
- Reports the state of the file in HOME

## tildr log

Shows the Git history of the repository, or of one file given by its HOME path.

```sh
tildr log
tildr log ~/.bashrc --limit 5
tildr log ~/.bashrc --patch
```

**Options:**

**-n**, **--limit** *\<COUNT\>*
:   Show at most this many commits. This is not a dry run.

**-p**, **--patch**
:   Show the changes of each commit.

**--less**
:   View the output in an interactive pager.

**Behavior:**

- A file's history covers the no-profile file and the variants of every profile
- Works for files that were deleted from the repository

## tildr stats

Shows statistics about managed files.

```sh
tildr stats
```

**Output example:**

```text
Managed files: 4
Total size: 9 B
Largest: .tmux.conf (3 B)
By extension: .lua (1), .conf (1)
```

**--json**
:   Print the statistics as JSON.

**Behavior:**

- Counts total managed files
- Calculates total size of managed files in `$HOME`
- Shows the largest managed file
- Shows file extension distribution (top 6)

## tildr doctor

Runs a health check against the Tildr environment and reports any issues.

```sh
tildr doctor
tildr doctor --fix
tildr doctor --json
```

**Options:**

**--fix**
:   Repair missing, outdated and orphaned links before checking. It runs the same work as `tildr apply`, never replaces regular files or directories in HOME, and runs the hooks when links change.

**--json**
:   Print the result as JSON.

**Checks performed:**

Repository
:   Repository directory exists.

Config
:   Config file exists at expected path.

Git
:   Repository is a Git repo and the working tree has no pending or untracked changes.

Permissions
:   Repository and managed files are accessible.

Disk
:   Repository total size on disk.

Symlinks
:   Effective active-profile symlinks are correct; reports broken or missing links, regular files in place of links, and orphaned links.

Secrets
:   No plaintext archive is left in `.tildr/`, the encrypted bundle is current, and every registered file is in `$HOME`.

`doctor` exits with a non-zero status when it finds any issue.

## tildr source-path

Prints the repository source path for one managed HOME file.

```sh
tildr source-path ~/.bash_profile
tildr source-path .bashrc --profile linux
```

**Output example:**

```text
~/.dotfiles/profiles/linux/.bash_profile
```

**Options:**

**--profile** *\<NAME\>*
:   Resolve the file from a specific profile variant.

## tildr repo path

Prints the absolute path to the configured Tildr repository.

```sh
tildr repo path
```

Useful for shell automation and aliases:

```sh
alias tildr-repo='cd "$(tildr repo path)"'
```

# APPLY AND REPAIR

## tildr apply

Applies repository state into `$HOME` by creating or repairing symlinks.

```sh
tildr apply
tildr apply --check
tildr apply --dry-run
tildr apply --force --verbose
```

**Options:**

**--check**
:   Verify that effective active-profile files are correctly linked without changing files. Exits with a non-zero status when a link is missing, broken, points to the wrong source, conflicts with a regular file, or is unexpectedly left from an inactive profile.

**--json**
:   Print the result of `--check` as JSON. Requires `--check`.

**--no-hooks**
:   Do not run the `apply` hooks of the repository.

**-n**, **--dry-run**
:   Preview actions.

**-v**, **--verbose**
:   Include unchanged or skipped entries in output.

**-f**, **--force**
:   Replace conflicting regular files or directories in `$HOME`. They are moved to the trash.

**-q**, **--quiet**
:   Suppress output.

**Behavior:**

- Creates missing symlinks for all files effective for the active profile
- Repairs broken or incorrect symlinks automatically
- Removes Tildr-owned symlinks for files that exist only in inactive profiles
- Removes the symlinks Tildr created whose source left the repository
- Skips regular files already present in `$HOME` unless `--force` is used
- With `--force`, replaced files and links are moved to the trash or removed; they are not deleted permanently
- With `--check`, only validates symlinks and reports missing, broken, conflicting, or unexpected HOME links, including orphaned links whose source left the repository
- Uses the repository as the source of truth
- Does not modify repository content
- Always idempotent — running multiple times produces the same result

## tildr prune

Removes symlinks in HOME that point into the repository when their file no longer exists.

```sh
tildr prune
tildr prune --dry-run
tildr prune --deep
```

**Options:**

**-n**, **--dry-run**
:   Show the links that would be removed.

**--deep**
:   Search the whole HOME, not only the places used by managed files.

**Behavior:**

- By default, looks at the recorded links, the top level of HOME, and the directories of managed files
- Removes only links that point into the repository and whose target is gone
- Never touches links to other places, nor files with another variant; use `tildr apply` for those

## tildr clean

Removes empty directories left inside profile storage.

```sh
tildr clean
tildr clean --dry-run
tildr clean --quiet
```

**Options:**

**-n**, **--dry-run**
:   Preview directories that would be removed.

**-q**, **--quiet**
:   Suppress per-directory output.

**Behavior:**

- Removes empty directories under `common/` and `profiles/<name>/`
- Keeps structural directories such as `common/`, `profiles/`, and profile roots
- Does not remove files or symlinks
- Runs automatically after `tildr profile mv`

## tildr undo

Undoes the last committed Tildr operation with `git revert`, then relinks HOME.

```sh
tildr undo
tildr undo --dry-run
tildr undo --force
```

**Options:**

**-n**, **--dry-run**
:   Show the operation that would be undone.

**-f**, **--force**
:   Undo without asking.

**Behavior:**

- Only committed operations count; `git.auto_commit` must be enabled. `apply` and `unlink` do not create commits, and `profile set` and `profile unset` normally do not either
- History is kept, so the undo is safe after a push
- Running it again undoes the operation before it
- Undoing `add` returns the file to HOME
- Refuses when the last commit was not made by Tildr, when it is the first commit of the repository, when it changed the encrypted secrets, or when an affected file has uncommitted changes

# ORGANIZE

## tildr profile

**profile set** *\<name\>*, **profile set --auto**
:   `set` activates a profile on this machine. `--auto` removes that choice and follows the match rules again.

**profile match** *\<name\>* **\[--host PATTERN\] \[--os NAME\] \[--env NAME\[=VALUE\]\]**
:   Adds a rule in `.tildr/profiles.json` that chooses the profile of a machine. All conditions of one rule must hold; run again to add alternatives. `--host` accepts `*` and `?` wildcards; `--os` accepts a system (`linux`, `macos`) or a distribution ID (`arch`, `debian`, `fedora`); `--env` matches a variable, optionally with its value.

**profile match** *\<name\>* **--clear**
:   Removes every rule of the profile. **profile match** without a name lists the rules.

**profile list --json**
:   Prints the profiles as JSON.

When several rules match, more conditions win, then the name. A choice made with `profile set` or `profile unset` on this machine wins over the rules. `profile current` shows the active profile and the reason it is active.

Manages profile variants for machine-specific dotfiles. This is the main workflow for keeping one dotfiles repository while switching between machines, distributions, jobs, or personal setups.

Files in `common/` are shared everywhere and are addressed as `no-profile` in profile commands. A named profile such as `linux`, `work`, or `laptop` can override any no-profile file. When you run `tildr profile set <name>`, Tildr stores that profile as active on this machine and immediately relinks `$HOME` so matching files point to `profiles/<name>/`, while everything else keeps pointing to `common/`. The active profile is stored per machine in `.tildr/local.json`, which Git ignores.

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
tildr profile set work                                          # activates and relinks $HOME
tildr profile current
tildr profile unset                                             # returns links to no-profile files
tildr profile migrate
tildr profile migrate --dry-run
```

**Subcommands:**

**create** *\<NAME\>* **\[--description** *\<DESC\>***\]**
:   Create a new profile using one path-safe name. `"common"`, `"no-profile"`, and `"default"` are reserved and cannot be used as profile names.

**add** *\<FROM\>* **\[-f** *\<FILES\>***\] --to** *\<TO\>*
:   Copy files between no-profile files (`no-profile`), profiles, or between profiles. With no `-f`, copies all eligible files from source (orphans for `no-profile`, all tracked files for a profile). Folders are expanded recursively.

**mv** *\<FROM\>* **\[-f** *\<FILES\>***\] --to** *\<TO\>*
:   Move files between no-profile files (`no-profile`), profiles, or between profiles. Same as `add` but removes the source files. Without `-f`, moves all eligible files from source.

**del** *\<NAME\> [-n] [-f]*
:   Delete a profile entirely. Removes it from `profiles.json`, deletes the `profiles/<name>/` directory, and restores orphaned files to `common/`. Variants that differ from the no-profile files are moved to the trash after confirmation; `-f`, `--force` skips the confirmation. `-n`, `--dry-run` shows what would happen and changes nothing.

**rename** *[\<FROM\>]* *[\<TO\>]* **[--description** *\<DESC\>***]**
:   Rename a profile and optionally replace its description. Prompts for missing names and description in interactive mode. When `--description` is omitted in CLI mode, the existing description is preserved. If the profile is active, updates the active profile name.

**list**
:   List all available profiles.

    `--long`, `-l`
:   Show the files in each profile.

    `--less`
:   Page the output through less.

    `<NAME>`
:   Show only the specified profile.

File arguments for `profile add -f` and `profile mv -f` are logical HOME paths. You can use `.bashrc`, `~/.bashrc`, `$HOME/.bashrc`, absolute paths inside `$HOME`, paths relative to your current directory when you are inside `$HOME`, or compatibility storage paths such as `common/.bashrc` and `profiles/linux/.bashrc`.

`profile rename` can run fully interactively:

```text
Enter current profile name:
Enter new profile name:
Enter description:
```

**set** *\<NAME\>*
:   Set the active profile and relink `$HOME` immediately. Stores the profile name in `.tildr/local.json`, for this machine only. Only one profile can be active at a time. Setting a new profile replaces the previous one. Matching files point to `profiles/<name>/`; files without a profile variant keep using `common/`.

**unset**
:   Unset the active profile and relink `$HOME` to no-profile files. Clears the active profile stored in `.tildr/local.json`. After unsetting, all files resolve to their no-profile version when available.

**current**
:   Show the currently active profile.

**migrate** **\[--dry-run\]**
:   Move old repo-root dotfiles into `common/`. Use this for older repositories that still store dotfiles directly at the repository root. It preserves relative paths and does not move Tildr internals or repository control files such as `.tildr/`, `.git/`, `.github/`, `.gitignore`, `.tildrignore`, or `profiles/`. Without `--dry-run`, performs the migration and commits. With `--dry-run`, shows what would be moved without making changes.

**Active Profile Behavior:**

The active profile is a per-file override mechanism. When `tildr apply`, `tildr status`, or `tildr doctor` processes a managed file, the resolution works as follows:

1. Check if the file has a variant in the active profile
2. If yes, use the profile variant (`profiles/<name>/<file>`)
3. If no, fall back to the no-profile version (`common/<file>`)
4. If no shared no-profile version exists, fall back to legacy `profiles/common/<file>`
5. If no legacy shared version exists, fall back to legacy `profiles/default/<file>` or root files

Files that exist only in an inactive named profile are not linked until that profile is activated. For every effective logical path, the active profile determines which physical variant is used.

Example: if the active profile is `work` and it tracks `.bashrc` and `.ssh/config`:

- `~/.bashrc` → `profiles/work/.bashrc` (profile variant)
- `~/.ssh/config` → `profiles/work/.ssh/config` (profile variant)
- `~/.gitconfig` → `common/.gitconfig` (no-profile version, not in profile)

Switching profiles applies the new links right away:

```sh
tildr profile set work
# ~/.bashrc now points to profiles/work/.bashrc when that variant exists

tildr profile set personal
# ~/.bashrc now points to profiles/personal/.bashrc when that variant exists

tildr profile unset
# ~/.bashrc falls back to the no-profile source at common/.bashrc
```

**Migration:**

Use `tildr profile migrate` when you have an older repository with dotfiles at the repository root or in legacy `profiles/common/` and want to adopt the profile layout. It moves shared dotfiles and directories into `common/`, preserving their relative paths. It does not move Tildr internals or repository control files such as `.tildr/`, `.git/`, `.github/`, `.gitignore`, `.tildrignore`, or named profiles under `profiles/`.

Preview the migration first:

```sh
tildr profile migrate --dry-run
```

Example dry-run output:

```text
  Would migrate: .bashrc -> common/.bashrc
  Would migrate: .gitconfig -> common/.gitconfig
  Would migrate: .config -> common/.config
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

**Behavior:**

- Profile definitions are stored in `.tildr/profiles.json` in the repository root
- The active profile of each machine is stored in `.tildr/local.json`, which is never committed. A profile chosen with `profile set` or `profile unset` on the machine wins. Otherwise a match rule that matches this machine decides. The `active` value that Tildr 0.3.3 or older wrote in `profiles.json` is used only when no rule matches
- `profile del` asks before it deletes variants that differ from the no-profile files, unless `-f`/`--force` is used. Those variants are moved to the trash. Variants that exist only in the profile are copied to `common/` first
- `no-profile` is the command argument for shared files stored in `common/`; `common` remains accepted for compatibility
- Legacy repositories with `profiles/common/` are still supported as a fallback
- `default` is only kept as a legacy compatibility fallback
- `add` copies files preserving the source; `mv` moves files atomically when possible
- Existing destination variants are skipped instead of overwritten
- `mv` removes empty source directories left after moving files
- Without `-f`, `add`/`mv` operate on all eligible files (orphans for `no-profile`, all tracked files for a profile)
- `del` removes the profile directory and restores orphaned files to `common/`
- `rename` supports empty profiles, renames the profile directory, updates the active profile name, and immediately repairs affected links
- `set` and `unset` immediately relink `$HOME` to the new effective profile
- `del` relinks `$HOME` after deletion, so removed active profiles fall back to no-profile files
- `apply` can be run manually to repair or reapply links using the active profile
- `status` uses the active profile to verify symlink targets match the expected variant
- `doctor` uses the active profile to check symlink integrity
- Files not in the active profile fall back to the no-profile version
- Only one profile can be active at a time
- Auto-commits changes to the repository

**Example structure:**

```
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

## tildr group

Manages named groups of managed files for batch operations.

```sh
tildr group list
tildr group create dev --files .bashrc .config/nvim
tildr group add dev --files .tmux.conf
tildr group add term --files .term
tildr group rm dev --files .tmux.conf
tildr group rm term --files .term
tildr group rename dev shell
tildr group delete dev
tildr group apply dev
tildr group unlink dev
```

Groups store logical HOME-relative paths. Existing `groups.json` entries using legacy `common/`, `profiles/<name>/`, `~`, or `$HOME` paths are normalized when loaded and saved in logical form on the next group mutation.

**Subcommands:**

**create** *\<NAME\>* **--files** *\<FILES\>*
:   Create a new group with the specified files or folders. Folders are expanded recursively.

**add** *\<NAME\>* **--files** *\<FILES\>*
:   Add files or folders to an existing group. Folders are expanded recursively. If no `--files` is provided, opens a file picker.

**rm** *\<NAME\>* **--files** *\<FILES\>*
:   Remove files or folders from a group. Folders remove all entries that start with that path recursively.

**rename** *[\<FROM\>]* *[\<TO\>]*
:   Rename a group. Prompts for missing names and preserves the group's file list.

**delete** *\<NAME\>*
:   Delete a group.

**list**
:   List all groups and their files.

**apply** *\<NAME\>*
:   Create symlinks for all files in the group.

**unlink** *\<NAME\>*
:   Remove symlinks for all files in the group.

**Behavior:**

- Groups are stored in `.tildr/groups.json` in the repository root
- Groups store logical `$HOME` paths, such as `.bashrc` or `.config/nvim/init.lua`
- `--files` accepts `$HOME` paths, `~`, `$HOME`, cwd-relative paths, `common/<path>`, and `profiles/<name>/<path>`
- `--files` accepts both files and folders; folders are expanded recursively
- `add` with a folder adds all files inside it (e.g. `--files .term` adds `.term/*.sh`, etc.)
- `rm` with a folder removes all entries that start with that path (e.g. `--files .term` removes `.term/behavior.sh`, `.term/colors.sh`, etc.)
- `rename` preserves the group's file list and only changes the group name
- When no `--files` is provided, `add` opens a file picker in the repository
- `apply` creates symlinks in `$HOME` for all files in the group
- `unlink` removes only symlinks that point into the repository; other files are skipped and reported
- Group operations work on files already managed by Tildr

## tildr exclude

Manages patterns in `.tildrignore` without editing the file manually.

```sh
tildr exclude add '*.log'
tildr exclude add cache/
tildr exclude rm '*.log'
tildr exclude list
```

**Subcommands:**

**add** *\<PATTERN\>*
:   Adds a gitignore-style pattern to `.tildrignore`. Duplicate patterns are ignored.

**rm** *\<PATTERN\>*
:   Removes the exact pattern from `.tildrignore`. Fails if the pattern is not found.

**list**
:   Prints all non-empty, non-comment lines from `.tildrignore`.

**Behavior:**

- Creates `.tildrignore` if it does not exist
- Patterns use gitignore-style matching semantics
- Patterns match both the repository storage path (`common/.config/app`) and the logical HOME path (`.config/app`)
- Patterns added here prevent files from being discovered by `list`, `status`, and `apply`
- Does not remove existing symlinks — use `tildr unlink` for that

## tildr hook

Runs commands in HOME after links change or after `tildr sync` pulls changes. Hooks are stored in `.tildr/hooks.json`.

```sh
tildr hook add apply 'echo relinked'
tildr hook list
tildr hook rm 1
tildr hook approve
```

**Subcommands:**

**add** *\<apply\|sync\> \<command\>*
:   Add a hook and approve it on this machine.

**list**
:   List the hooks and whether they are approved on this machine.

**rm** *\<number\>*
:   Remove a hook by its number in `hook list`.

**approve** **\[-f, --force\]**
:   Review the hooks of the repository and allow them on this machine. `-f` approves without asking.

**Behavior:**

- `apply` hooks run after links are created, changed or removed; `sync` hooks run after `tildr sync` pulls changes
- Commands run with `sh -c` in HOME
- A hook from a clone or another machine does not run until `tildr hook approve` runs on this machine
- Approvals are stored in `approved-hooks.json`, next to `config.toml`, with the exact command; a changed command needs a new approval
- A failing hook is a warning
- `--no-hooks` on `tildr apply` and `tildr sync` skips the hooks

# SECRETS

## tildr secret

Manages encryption of sensitive files in your dotfiles repository using GPG.

```sh
tildr secret add ~/.ssh/id_rsa
tildr secret rm .ssh/id_rsa
tildr secret list
tildr secret encrypt
tildr secret decrypt
```

**Subcommands:**

**add** *\<FILE\>*
:   Registers a file as sensitive, re-encrypts the full bundle first, then adds its actual profile source path to `.gitignore` and removes that source from Git tracking if already tracked. When the file was tracked, earlier commits remain readable in the Git history; replace the secret if the repository was shared.

**rm** *\<FILE\>*
:   Unregisters a file from the manifest and re-encrypts the bundle without it. Accepts logical, `~`, `$HOME`, absolute HOME, and current-directory paths. If no files remain, the bundle is deleted. The original file in `$HOME` is not touched.

**list**
:   Lists all sensitive files currently registered in `.tildr/encrypted-items`.

**status** **\[--json\]** **\[--verify\]**
:   Shows the state of each registered file: encrypted, changed after it was encrypted, not in HOME, or not in the bundle. It compares dates and does not need a passphrase. `--verify` decrypts the bundle and compares contents. It never shows the content of a file. `--json` prints the result as JSON. It exits with a non-zero status when a file needs attention.

**encrypt**
:   Manually re-encrypts all registered files into the bundle using their current content from `$HOME`.

**decrypt** **\[-f\]**
:   Decrypts the bundle and restores all registered files to their original locations in `$HOME`. Local files that differ from the bundle are listed, and Tildr asks before replacing them. `-f`, `--force` replaces them without asking. If you refuse, the local versions are kept and the other files are restored.

**Upgrade note:** bundles written by Tildr 0.3.3 or older may hold only links for managed files, not their content. On a machine that still has the files, run `tildr secret encrypt` and then `tildr sync`.

**Behavior:**

- GPG must be installed and available in `PATH`
- Two encryption modes are supported, configured via `[crypto].mode` in `config.toml`:
  - `symmetric` (default) — passphrase only, no key pair required
  - `asymmetric` — uses an existing GPG key pair; `[crypto].gpg_key` sets the recipient
- In asymmetric mode, if `gpg_key` is not set, Tildr prompts interactively and saves the chosen key to config
- Sensitive sources may physically live under `common/` or `profiles/<name>/`, but they are ignored and removed from Git tracking; only the encrypted bundle is committed
- Only the encrypted bundle `.tildr/encrypted.gpg` and the plaintext manifest `.tildr/encrypted-items` are committed
- `tildr sync` re-encrypts the bundle only when a registered file changed
- `tildr mv` of a registered secret updates its registration and the bundle
- `tildr import` automatically decrypts after cloning if a bundle is present
- Auto-commits the repository when `git.auto_commit = true`

# SYNCHRONIZE AND BACK UP

## tildr sync

Synchronizes the repository with its configured Git remote in both directions.

```sh
tildr sync
tildr sync --dry-run
tildr sync --force
```

**Options:**

**-n**, **--dry-run**
:   Preview pull, merge, and push actions without executing.

**-f**, **--force**
:   Use `--force-with-lease` for the final `git push`.

**-q**, **--quiet**
:   Suppress output.

**--no-hooks**
:   Do not run the hooks of the repository.

**Behavior:**

- Uses the current branch dynamically
- Uses the branch tracking remote and upstream branch from Git config when an upstream exists
- Falls back to `[git] sync_remote` and `[git] sync_branch` when the branch has no upstream
- Uses the current local branch name when `git.sync_branch` is empty
- Stops with a configuration hint when there is no upstream and `git.sync_remote` is empty
- Auto-commits pending repository changes before syncing when `git.auto_commit = true`
- Uses the commit message `tildr: sync local changes` for automatic sync commits
- In `--dry-run` mode, reports whether it would auto-commit without staging or committing files
- Fetches from the tracked remote before deciding what to do
- If only local commits exist, pushes them
- If only remote commits exist, performs a fast-forward pull
- If both local and remote commits exist, simulates a merge first
- Reapplies the effective profile after pulls and merges so new, moved, or removed files are reconciled in `$HOME`
- Stops when Git has an unfinished operation, such as a merge, rebase, cherry-pick, or unresolved conflicts, and does not auto-commit in that case
- Works with an empty remote branch: all local commits are pushed
- On a merge conflict, the merge is undone and the message says how to resolve it
- Re-encrypts the secret bundle only when a registered file changed; with `--dry-run` nothing is re-encrypted
- Keeps the existing secret bundle when a registered file is missing from `$HOME`, and says how to restore it
- Uses the saved Git availability from Tildr config instead of probing `PATH` on every run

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

## tildr git

Runs Git commands inside the Tildr repository.

```sh
tildr git status
tildr git log --oneline
tildr git -- remote -v
tildr git push
```

**Behavior:**

- `tildr git status` without options keeps its short output: a success message when the repository is clean, and an informational message plus the normal `git status` output when there are changes. With options, such as `tildr git status --short`, the command is passed to Git
- Any other Git command is passed to Git in the repository, with its arguments
- Use `--` before arguments that Tildr could read as its own options, for example `tildr git -- remote -v`
- Keeps the exit code of Git, so scripts can rely on it
- Fails when the repository is not under Git

## tildr backup

Creates a compressed tarball backup of the repository.

```sh
tildr backup
tildr backup --output ~/my-backup.tar.gz
```

**Options:**

**--output** *\<FILE\>*
:   Custom output path for the backup file.

**Behavior:**

- Creates a `.tar.gz` archive of the entire repository
- Default output: `~/.dotfiles-backup-YYYY-MM-DD-HHMMSS.tar.gz` in `$HOME`
- The file is readable and writable only by its owner (mode `600`)
- Refuses an output path inside the repository
- Shows the backup file size after creation
- Warns when the repository has registered secrets, because the backup is not encrypted
- Requires `tar` to be installed on the system

**backup list**
:   Lists the backups in HOME (files named `.dotfiles-backup-*.tar.gz`), newest first.

**backup restore** *[file]* **\[--to DIR\]** **\[-f, --force\]**
:   Replaces the repository with a backup, by default the newest one in HOME. Asks first; the current repository is kept as `<repository>-before-restore-<date>` and HOME is relinked. `--to DIR` only extracts the backup into a new directory.

## tildr snapshot

Generate a reproducible bootstrap script from the current Tildr setup.

```sh
tildr snapshot > setup.sh
tildr snapshot --output ~/setup.sh
chmod +x setup.sh
./setup.sh
```

**Options:**

**--output** *\<FILE\>*
:   Custom output file path, written as an executable script (mode `755`). If omitted, prints to stdout.

**Behavior:**

- Generates a shell script that reproduces the entire Tildr setup on a new machine
- Auto-detects the git remote URL for the clone step
- Checks prerequisites: tildr always, git only when Git operations are enabled, and gpg only when the encrypted bundle exists
- Selects the active profile of this machine with `tildr profile set`, because the active profile is local to each machine
- Preserves the configured repository location relative to `$HOME`
- Clones the repository or creates it if it doesn't exist
- Initializes or updates Tildr config to point at that exact destination
- Runs `tildr apply` to create symlinks
- Decrypts secrets if `.tildr/encrypted.gpg` exists
- Output is idempotent — safe to run multiple times

# INTERACTIVE BEHAVIOR

When a target is omitted, the following commands open an interactive file picker over the list of managed files:

- `add` (picks from `$HOME` instead of the repository)
- `cat`
- `edit`
- `unlink`
- `restore`
- `del`
- `mv`

When the number of managed files exceeds `core.search_threshold` (default: `15`), the picker shows a search step first. Type a fragment to filter the list by fuzzy match, or press enter with an empty input to skip filtering and see the full list.

# ENVIRONMENT VARIABLES

**EDITOR**
:   Editor used by `tildr edit`. Falls back to `$VISUAL`, then `nano`.

**VISUAL**
:   Alternative editor used by `tildr edit` if `$EDITOR` is not set.

**PAGER**
:   Pager used by `tildr cat --less` and `tildr status --less`. Falls back to `less -RFX`.

**NO_COLOR**
:   When set, disables all colored output regardless of `core.color` config.

# SEE ALSO

**tildr(1)**, **tildr-config(1)**, **tildr-security(1)**, **tildr-plugins(1)**

# AUTHORS

Maintained by the Tildr contributors.
Source code and issue tracker: <https://github.com/orbitbits/tildr>
