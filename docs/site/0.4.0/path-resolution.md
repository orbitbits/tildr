---
layout: doc
part: 4
section: Path Handling
menu: tildr
version: "0.4.0"
doc_product: tildr
logo: https://raw.githubusercontent.com/orbitbits/tildr/refs/heads/main/.github/brand/logo-text/compact/tildr-variation-3.svg
title: Resolution Rules
description: How Tildr turns the path arguments of each command into a file in HOME or in the working directory.
date: 2026-04-18 17:59:04 -0300
tags: [Rust, CLI, Declarative, Dotfiles, Synchronization, Reproducible]
permalink: /tildr/documentation/0.4.0/path-resolution/
---

## Path Resolution Rules

This page explains how a path argument is turned into a file. Commands that manage
files read their paths as `$HOME` paths. A few commands that write files, such as
`tildr init --repo` and the export options, use the current working directory.

---

### Rule for Managed Files

For the commands that manage files (`add`, `restore`, `unlink`, `del`, `cat`,
`edit`, `mv`, `adopt`, `diff`, `why`, `log`, `secret add`, and others), a path
argument is resolved in this order:

1. `~` and `$HOME` are expanded to the home directory: `~/.bashrc`, `$HOME/.bashrc`
2. An absolute path is used as it is
3. A relative path starting with `./` or `../`, or a relative path that already
   exists, is taken from the current directory, when that directory is inside `$HOME`
4. Any other relative path is taken from `$HOME`

Paths outside `$HOME` are refused: Tildr manages only files inside it. The error reads: `<path> is outside your HOME directory. Tildr manages only files inside it.`

```sh
# These are equivalent (run from any directory):
tildr add .config/starship.toml
tildr add ~/.config/starship.toml
tildr add $HOME/.config/starship.toml
```

When the current directory is inside `$HOME`, a path that exists there is taken
from that directory:

```sh
cd ~/Documents
tildr add document.ods          # ~/Documents/document.ods, because the file exists there
tildr add ./notes.md            # ~/Documents/notes.md
```

#### Paths with Spaces

Quote paths that contain spaces:

```sh
tildr add '.config/my app/config.toml'
tildr unlink '.config/my app/config.toml'
```

---

### Commands and Their Base

| Command | Path base | Accepts `~` and `$HOME`? |
|---------|-----------|--------------------------|
| `tildr add`, `restore`, `unlink`, `del`, `cat`, `edit`, `mv` | `$HOME` (rule above) | Yes |
| `tildr adopt`, `diff`, `why`, `log` | `$HOME` (rule above) | Yes |
| `tildr profile add/mv -f` | `$HOME` (rule above) | Yes |
| `tildr secret add/rm` | `$HOME` (rule above) | Yes |
| `tildr init --repo` | Current directory, must end up inside `$HOME` | Yes |
| `tildr list --export` / `--import` | Current directory | Yes |
| `tildr backup --output` | Current directory | Yes |
| `tildr snapshot --output` | Current directory | Yes |

---

### Path Resolution for `tildr init --repo`

The `--repo` flag for `tildr init` resolves paths differently:

| Input Type | Resolution |
|------------|------------|
| `~/...` | Expanded from `$HOME` |
| `/absolute/path` | Must be inside `$HOME` |
| `relative/path` | Resolved from current working directory, must end up inside `$HOME` |

```sh
# Home-relative
tildr init --repo ~/.dotfiles
# Creates: $HOME/.dotfiles

# Relative from CWD (must end up inside $HOME)
cd ~
tildr init --repo .dotfiles
# Creates: $HOME/.dotfiles

# Relative from CWD (invalid — ends up outside $HOME)
cd /tmp
tildr init --repo dotfiles
# Error: repository must be inside $HOME
```

---

### Path Resolution for `tildr secret add`

`tildr secret add` uses the rule above. The file must exist in `$HOME` when it is
registered:

```sh
# These are equivalent:
tildr secret add ~/.ssh/id_rsa
tildr secret add .ssh/id_rsa
```

---

### Path Resolution for `tildr list --export` and `--import`

Export and import paths are resolved from the **current working directory**:

```sh
# Export to a file in the current directory
tildr list --export tildr-files.json

# Export to an absolute path
tildr list --export /tmp/tildr-files.json

# Import from a home-relative path
tildr list --import ~/tildr-files.json
```

---

### Path Resolution for `tildr backup --output`

Without `--output`, the backup is created in `$HOME`, not in the current directory:

```sh
# Create backup in $HOME
tildr backup
# Creates: $HOME/.dotfiles-backup-YYYY-MM-DD-HHMMSS.tar.gz

# Create backup in a specific location
tildr backup --output ~/backups/dotfiles.tar.gz
```

---

### Edge Cases

#### Symlinks as Arguments

Tildr does not follow a symlink given as an argument. It manages the link's own
name, and it stores the content of the file the link points to under that name.

```sh
# ~/.current-shell is a symlink to ~/.zshrc
tildr add ~/.current-shell
# Stores the content under common/.current-shell
# ~/.zshrc stays where it is and is not managed
```

#### Directories

Directory arguments are expanded recursively to the effective files of the active profile, with no-profile fallbacks, under that path:

```sh
# Adds all files under .config/nvim/
tildr add .config/nvim

# Unlinks all effective managed files under .config/
tildr unlink .config
```

#### Already Managed Files

If a file is already managed by Tildr, running `tildr add` on it again is a no-op:

```sh
tildr add ~/.bashrc    # First time — adds the file
tildr add ~/.bashrc    # Second time — skipped (already managed)
```

---

### Summary

| Rule | Example |
|------|---------|
| `~`, `$HOME`, absolute | `~/.bashrc`, `$HOME/.bashrc`, `/home/user/.bashrc` |
| `./` or `../`, or an existing relative path in the current directory (inside `$HOME`) | `./notes.md` |
| Any other relative path | `.bashrc` (taken from `$HOME`) |
| Outside `$HOME` | Refused |
