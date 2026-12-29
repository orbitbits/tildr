---
layout: doc
part: 1
section: Introduction
menu: tildr
version: "0.4.0"
doc_product: tildr
logo: https://raw.githubusercontent.com/orbitbits/tildr/refs/heads/main/.github/brand/logo-text/compact/tildr-variation-3.svg
title: What is Tildr?
description: "Introduction to Tildr: what it manages, how it works, its concepts and how it compares to other tools."
date: 2026-04-18 17:59:04 -0300
tags: [Rust, CLI, Declarative, Dotfiles, Synchronization, Reproducible, HOME-state]
permalink: /tildr/documentation/0.4.0/
---

## Introduction

Tildr is a command-line tool that keeps the files of your `$HOME` in a Git repository and links them back into `$HOME` with symlinks. Each managed file has one real copy, in the repository, and one symlink in `$HOME`. You can rebuild the same environment on another machine by importing the repository.

## Key Features

| Feature | Description |
|---------|-------------|
| Symlink-based model | Real files live in the repository; `$HOME` holds symlinks that point to them |
| Git integration | Optional automatic commits, sync with a remote, and the full history of every change |
| Secret detection | `tildr add` looks for private keys, tokens and files such as `.env` before it moves anything |
| Secret encryption | GPG encryption for sensitive files, kept out of Git in plaintext |
| Undo and history | `tildr undo` reverts the last committed operation with `git revert`; `tildr log` shows the history of a file |
| Diff and explanation | `tildr diff` compares the repository with `$HOME` or two profiles; `tildr why` explains which variant is used |
| Hooks | Commands that run after links change or after a sync; each one must be approved on each machine |
| Profiles | Profile variants for work, personal and other setups, chosen by hand or by match rules |
| Automatic profiles | Match rules in the repository select the profile of a machine by host name, system or environment variable |
| Groups | Batch operations on named groups of managed files |
| Backup and restore | Tarball backups of the repository, listed and restored with `tildr backup` |
| Suggestions | `tildr suggest` finds common dotfiles in `$HOME` that could be managed |
| Interactive pickers | When a command has no target, a file picker lists the managed files |

## How It Works

1. `tildr add` moves a file from `$HOME` into the repository and creates a symlink at its old place.
2. The repository is the source of truth. `$HOME` contains the links that represent the applied state.
3. `tildr apply` creates missing links and repairs broken ones. It does not replace regular files unless `--force` is given.
4. `tildr status` and `tildr doctor` report differences between the repository and `$HOME`.
5. `tildr sync` commits pending changes, fetches, pulls or merges from the Git remote, applies the result to `$HOME`, and pushes.

Directories are handled recursively. Tildr manages files; a directory command acts on the files under that path.

## Concepts

| Term | Meaning |
|------|---------|
| Managed file | A file of `$HOME` that Tildr has moved into the repository and linked back |
| Repository | The Git repository that stores the managed files; `~/.dotfiles` by default |
| Shared files (no profile) | Managed files stored in `common/`, used on every machine unless a profile overrides them |
| Profile variant | A version of a managed file stored in `profiles/<name>/`, used while its profile is active |
| Group | A named list of managed files, for batch operations |
| Secret | A managed file registered with `tildr secret`; only its encrypted bundle is committed |

## Architecture

Tildr is organized in five layers, from the user interface down to the shared helpers:

```text
┌─────────────────────────────────────────────────────────┐
│                        CLI Layer                        │
│                    (tildr-cli + clap)                   │
│         Argument parsing, help text, completions        │
├─────────────────────────────────────────────────────────┤
│                       Domain Layer                      │
│                      (tildr-domain)                     │
│            Command variants, type definitions           │
├─────────────────────────────────────────────────────────┤
│                      Commands Layer                     │
│                     (tildr-commands)                    │
│             Business logic, file operations             │
├─────────────────────────────────────────────────────────┤
│                        Core Layer                       │
│      (tildr-core, tildr-fs, tildr-git, tildr-repo)      │
│           Config, filesystem, Git, repository           │
├─────────────────────────────────────────────────────────┤
│                       Utils Layer                       │
│                 (tildr-utils, tildr-ui)                 │
│             Formatting, pager, color, icons             │
└─────────────────────────────────────────────────────────┘
```

### Crate Structure

| Crate            | Purpose                                        |
|------------------|------------------------------------------------|
| `tildr`          | Binary entry point                             |
| `tildr-cli`      | Clap-based CLI definitions and completions     |
| `tildr-domain`   | Command and option types shared by the CLI and the commands |
| `tildr-commands` | Business logic for all commands                |
| `tildr-core`     | Configuration loading, context, error types    |
| `tildr-fs`       | Symlink operations, path utilities             |
| `tildr-git`      | Git integration (auto-commit, status)          |
| `tildr-repo`     | Repository scanning and managed file discovery |
| `tildr-crypto`   | GPG encryption, manifest management            |
| `tildr-utils`    | Formatting, pager, filesystem helpers          |
| `tildr-ui`       | Terminal output, colors, icons, prompts        |

## Comparison

| Feature | Tildr | GNU Stow | chezmoi | yadm |
|---------|-------|----------|---------|------|
| Storage | Symlinks into `$HOME` | Symlinks | Generated copies (not symlinks) | Files in `$HOME` tracked by a Git repository |
| Language | Rust | Perl | Go | Bash |
| Secret management | GPG | No secret management | Built-in age and GPG | GPG or OpenSSL |
| Git | Optional automatic commits | No built-in Git | Optional automatic commits | Git commands |
| Differences per machine | Profiles with match rules | — | Templates | Alternate files |

## Name

The name comes from the tilde (`~`), the Unix symbol for the home directory. Tildr is the short form of *Tilde* chosen for the project.

## Where to Go Next

* [Quick Start](/tildr/documentation/quick-start/): install Tildr, set up the first repository and run the everyday commands
* [Core Commands](/tildr/documentation/commands/): every command, with its options and examples
* [Configuration](/tildr/documentation/configuration/): the settings of `config.toml` and the environment variables
* [Repository Model](/tildr/documentation/repository-model/): where managed files are stored and what Git tracks
* [Resolution Rules](/tildr/documentation/path-resolution/): how path arguments are resolved
* [Secret Management](/tildr/documentation/secret-management/): encrypting, checking and restoring sensitive files
* [Ignore Patterns](/tildr/documentation/ignore-support/): excluding paths with `.tildrignore`
* [File Manager Plugins](/tildr/documentation/plugins/): Nautilus and Dolphin integration
