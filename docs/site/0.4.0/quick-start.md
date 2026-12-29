---
layout: doc
part: 0
section: Quick Start
menu: tildr
version: "0.4.0"
doc_product: tildr
logo: https://raw.githubusercontent.com/orbitbits/tildr/refs/heads/main/.github/brand/logo-text/compact/tildr-variation-3.svg
title: Quick Start
description: Install Tildr, set up the first repository, and run the everyday commands step by step.
date: 2026-04-18 17:59:04 -0300
tags: [Rust, CLI, Declarative, Dotfiles, Synchronization, Reproducible]
permalink: /tildr/documentation/0.4.0/quick-start/
---

## Getting Started

This guide installs Tildr, creates the first repository, and shows the everyday commands. Each step names the command it runs and what it changes. The full reference is in [Core Commands](/tildr/documentation/commands/).

## Prerequisites

| Requirement | Minimum        | Notes                                           |
|-------------|----------------|-------------------------------------------------|
| **OS**      | Linux or macOS | Windows is not currently supported              |
| **Git**     | 2.0+           | Optional but recommended for full functionality |
| **GPG**     | 2.0+           | Required only for `tildr secret` commands       |
| **Rust**    | 1.90.0+        | Required only for building from source          |

## Installation

**Linux — script (any distro):**

```sh
curl -fsSL https://orbitbits.com/tildr/linux.sh | sh
```

This script:

- Detects your distribution and installs the appropriate package
- Installs the Nautilus plugin if GNOME Files is detected
- Installs the Dolphin plugin if KDE Dolphin is detected

**macOS — script:**

```sh
curl -fsSL https://orbitbits.com/tildr/macos.sh | sh
```

**Debian / Ubuntu / Mint — apt repository:**

```sh
# Import GPG key
curl -fsSL https://packages.orbitbits.com/keys/orbitbits.gpg \
  | sudo gpg --dearmor -o /usr/share/keyrings/orbitbits.gpg

# Add repository
echo "deb [signed-by=/usr/share/keyrings/orbitbits.gpg] https://packages.orbitbits.com/deb stable main" \
  | sudo tee /etc/apt/sources.list.d/orbitbits.list

# Install
sudo apt update && sudo apt install tildr
```

**Arch Linux — pacman repository:**

```sh
# Import GPG key
curl -fsSL https://packages.orbitbits.com/keys/orbitbits.gpg -o /tmp/orbitbits.gpg
sudo pacman-key --add /tmp/orbitbits.gpg
sudo pacman-key --lsign-key DE28149E82A46E5182C42E716FC4906130203368

# Add repository
curl -fsSL https://packages.orbitbits.com/arch/orbitbits.conf | sudo tee -a /etc/pacman.conf

# Install
sudo pacman -Syu
sudo pacman -S tildr
```

**Arch Linux — AUR (yay):**

```sh
yay -S tildr-bin
```

Only one of `tildr` and `tildr-bin` can be installed at a time.

**Fedora / RHEL — RPM repository:**

```sh
# Import GPG key
sudo rpm --import https://packages.orbitbits.com/keys/orbitbits.gpg

# Add repository
sudo dnf config-manager addrepo \
  --from-repofile=https://packages.orbitbits.com/rpm/orbitbits.repo

# Install
sudo dnf install tildr
```

**From source (any platform):**

```sh
cargo install tildr
```

Or clone and build:

```sh
git clone https://github.com/orbitbits/tildr.git
cd tildr
cargo build --release
# Binary at target/release/tildr
```

## Verify Installation

```sh
tildr --version
tildr info credits
```

## First Setup

### Step 1 — Initialize

```sh
tildr init
```

This creates:

- `~/.dotfiles/` — your Tildr repository
- `~/.config/tildr/config.toml` — your configuration file
- A Git repository inside `~/.dotfiles/` (if Git is available)

### Step 2 — Discover Files

```sh
tildr suggest
```

Tildr scans `$HOME` for common dotfile patterns (shell configs, editor configs, terminal emulators, git, and others) and lists the files that could be managed. Use `tildr suggest --add` to choose from the list.

### Step 3 — Add Files

```sh
# Add individual files
tildr add ~/.bashrc
tildr add ~/.zshrc ~/.gitconfig ~/.tmux.conf

# Add a directory (traversed recursively)
tildr add .config/nvim
```

Each `add` command:

1. Moves the file from `$HOME` into `~/.dotfiles/common/` (files of a profile go to `~/.dotfiles/profiles/<name>/`)
2. Creates a symlink at the original location
3. Commits to Git, if `git.auto_commit = true`

Before it moves anything, `tildr add` checks the files for secrets such as private keys, tokens and `.env` files. In a terminal it asks what to do; without a terminal it stops and changes nothing.

### Step 4 — Check Status

```sh
tildr status
```

`tildr status` prints only the problems of the files that are effective for the active profile. When everything is linked, it prints a short summary:

```text
✔ All 3 files linked correctly.

run: tildr list   (to see all tracked files)
```

Use `tildr status --all` to show the full table. The status values are:

| Status           | Meaning                                                        |
|------------------|----------------------------------------------------------------|
| `linked`         | Symlink exists and points to the correct repository file       |
| `missing_link`   | Repository file exists but the home symlink is absent          |
| `broken_symlink` | A symlink exists but points to a wrong target                  |
| `not_a_symlink`  | A regular file or directory exists where the symlink should be |

`tildr status` exits with a non-zero status when it finds a problem.

### Step 5 — Verify Setup

```sh
tildr doctor
```

`doctor` checks the repository, the configuration file, the Git state, file permissions, disk usage, the symlinks and the secrets. `tildr doctor --fix` repairs missing and outdated links; it never replaces your files.

### Step 6 — Create Backup

```sh
tildr backup
```

Creates a `.tar.gz` archive of the repository at `~/.dotfiles-backup-YYYY-MM-DD-HHMMSS.tar.gz`. The file is readable only by you.

## Set Up Another Machine

On a new machine, install Tildr and import the repository from its Git URL:

```sh
tildr import https://github.com/you/dotfiles.git
```

`import` clones the repository and applies it. Choose the profile of the machine with `tildr profile set <name>`, or let the match rules choose it (see the Optional Features section below).

Hooks that come from the repository do not run on a new machine until you approve them there:

```sh
tildr hook list
tildr hook approve
```

## Everyday Use

```sh
# Apply repository state to $HOME (repairs symlinks)
tildr apply

# Check for problems
tildr status

# Show what differs from the repository
tildr diff ~/.bashrc

# Take a file that became a regular file in $HOME back into the repository
tildr adopt ~/.bashrc

# Undo the last committed Tildr operation
tildr undo

# View statistics about managed files
tildr stats

# See Git changes inside the repository
tildr git status

# Sync with a remote (bidirectional pull/push)
tildr sync

# Open the repository in your file manager
tildr open
```

`tildr diff` shows the differences as a unified diff: lines with `-` come from the repository and lines with `+` come from `$HOME`. `tildr adopt` moves the `$HOME` version into the repository and links it again. `tildr undo` reverts the last committed operation with `git revert`, so the history is kept; run it again to undo the operation before it.

To move files back to `$HOME`, use `tildr restore`. To remove links without touching the repository, use `tildr unlink`. `tildr del` deletes a managed file from the repository and moves it to the trash; `--purge` deletes it permanently.

If your repository branch has no upstream, set the sync remote in `~/.config/tildr/config.toml`:

```toml
[git]
auto_commit = true
sync_remote = "origin"
sync_branch = "main"
```

With `auto_commit = true`, `tildr sync` commits pending changes before it fetches, pulls, merges and pushes. See [Configuration](/tildr/documentation/configuration/) for every setting.

## Optional Features

### Secrets

```sh
tildr secret add ~/.ssh/id_rsa
tildr secret status
tildr secret encrypt
tildr secret decrypt
```

`tildr secret add` encrypts the file with GPG and keeps its plaintext out of Git; only the encrypted bundle is committed. `tildr secret status` shows the state of each registered file without showing its content. See [Secret Management](/tildr/documentation/secret-management/).

### Groups

```sh
tildr group create dev --files .bashrc .zshrc .tmux.conf
tildr group apply dev
tildr group unlink dev
```

A group applies or unlinks several managed files at once. See [Core Commands](/tildr/documentation/commands/).

### Profiles and Match Rules

```sh
tildr profile create work --description "Work laptop"
tildr profile add no-profile --files .bashrc .ssh/config --to work
tildr profile match work --host 'work-*'
tildr profile set --auto
tildr profile current
```

`tildr profile set work` activates a profile on this machine and relinks `$HOME`. A match rule selects a profile by host name, system or environment variable, and it is shared through the repository. `tildr profile current` shows the active profile and the reason it is active. See [Repository Model](/tildr/documentation/repository-model/).

### Hooks

```sh
tildr hook add apply 'echo "links updated"'
tildr hook approve
```

A hook runs a shell command in `$HOME` after links change or after `tildr sync` pulls changes. It runs on a machine only after `tildr hook approve` on that machine. See [Core Commands](/tildr/documentation/commands/).

## Shell Aliases

Add these to your `~/.bashrc` or `~/.zshrc`. Keep only the ones you use:

```sh
# Jump to the Tildr repository
alias tcd='cd "$(tildr repo path)"'

# Quick status check
alias tstatus='tildr status --counter'

# Quick apply
alias tapply='tildr apply'

# Quick sync
alias tsync='tildr sync'

# Edit a managed file by name
alias tedit='tildr edit'

# Open the repository in your file manager
alias topen='tildr open'
```

A child process cannot change the directory of the shell that started it, so `tcd` uses `tildr repo path` instead of a `tildr` command that changes directory.

## Troubleshooting

**Repository must be inside $HOME:**

Tildr requires the repository to be inside your home directory. Move the repository, then point Tildr to the new path and relink:

```sh
mv ~/.dotfiles ~/dotfiles-new
tildr config set core.repo '~/dotfiles-new'
tildr apply
```

Running `tildr apply` before `core.repo` is updated fails with "Repository not initialized".

**Symlinks are broken:**

Run `tildr apply` to repair them:

```sh
tildr apply
```

**GPG not found:**

Install GPG for your platform:

```sh
# Debian/Ubuntu
sudo apt install gnupg

# Arch Linux
sudo pacman -S gnupg

# macOS
brew install gnupg
```

**File already managed:**

If a file is already managed by Tildr, running `tildr add` on it again is a no-op:

```sh
tildr add .bashrc    # First time — adds the file
tildr add .bashrc    # Second time — skipped (already managed)
```

**Interactive picker not showing:**

If the number of managed files is below `core.search_threshold` (default: `15`), the picker shows the full list directly. If it exceeds the threshold, a search step appears first.

**Auto-commit not working:**

Check the setting:

```sh
tildr config get git.auto_commit
```

Ensure `git.auto_commit = true` is set. Also ensure Git is available and `git.available = true`.

## Next Steps

- [What is Tildr?](/tildr/documentation/): what Tildr is, its concepts and how it compares to other tools
- [Core Commands](/tildr/documentation/commands/): every command with its options and examples
- [Configuration](/tildr/documentation/configuration/): every setting of `config.toml`
- [Repository Model](/tildr/documentation/repository-model/): where managed files are stored and what Git tracks
- [Resolution Rules](/tildr/documentation/path-resolution/): how path arguments are resolved
- [Secret Management](/tildr/documentation/secret-management/): encrypting, checking and restoring sensitive files
- [Ignore Patterns](/tildr/documentation/ignore-support/): excluding paths with `.tildrignore`
- [File Manager Plugins](/tildr/documentation/plugins/): Nautilus and Dolphin integration
