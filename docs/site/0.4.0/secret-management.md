---
layout: doc
part: 8
section: Encryption
menu: tildr
version: "0.4.0"
doc_product: tildr
logo: https://raw.githubusercontent.com/orbitbits/tildr/refs/heads/main/.github/brand/logo-text/compact/tildr-variation-3.svg
title: Secret Management
description: How Tildr encrypts sensitive files with GPG, keeps them out of Git, and restores them.
date: 2026-04-18 17:59:04 -0300
tags: [Rust, CLI, Declarative, Dotfiles, Synchronization, Reproducible]
permalink: /tildr/documentation/0.4.0/secret-management/
---

<!-- markdownlint-disable MD024 -->

## `tildr secret`

Manages encryption of sensitive files in your dotfiles repository using GPG encryption.

Some files you manage with Tildr — such as SSH keys, GPG private keys, or any file containing credentials — should never be stored in plain text in a repository, especially a public one. `tildr secret` solves this by encrypting those files into a single encrypted bundle that is safe to commit and push.

### How it works

Tildr maintains two files at the root of your repository:

* `.tildr/encrypted-items` — a plaintext manifest listing the relative paths of all registered sensitive files, one per line. This file is committed to the repository.
* `.tildr/encrypted.gpg` — an encrypted bundle containing all the registered files packed together. This file is also committed to the repository.

Sensitive files managed through symlinks may physically live under `common/` or `profiles/<name>/`, but they are **never kept in Git tracking**. When you register a file with `tildr secret add`, Tildr adds the effective physical source path to `.gitignore` and removes that source from Git tracking if necessary. Only the encrypted bundle enters version control.

### Encryption model

Tildr supports two GPG encryption modes, configured via `[crypto].mode` in `config.toml`:

**Symmetric** (`mode = "symmetric"`, default):

* No key pair required — only a passphrase
* GPG prompts for the passphrase via the system pinentry on first use
* The same passphrase must be used to decrypt on any machine
* Simpler setup, suitable for single-user environments

**Asymmetric** (`mode = "asymmetric"`):

* Uses an existing GPG key pair — no separate passphrase to remember
* `[crypto].gpg_key` must be set to the recipient key ID or email, or Tildr prompts interactively on first use and saves the choice automatically
* Decryption uses the private key silently (subject to GPG Agent caching)
* Preferred when you already manage GPG keys and want to reuse them on each machine

In both modes:

* GPG must be installed on the system (`gpg` in `PATH`)
* Tildr packs the content of all registered files into a tar archive and encrypts it as a single `.tildr/encrypted.gpg` bundle. The archive is piped to GPG, so no plaintext archive is written in the repository
* Files are archived with **relative paths** so they extract correctly to any `$HOME` regardless of username or machine
* Decryption is always automatic — GPG detects the encryption type from the bundle

### Subcommands

```sh
tildr secret add <FILE>
tildr secret rm <FILE>
tildr secret list
tildr secret encrypt
tildr secret decrypt
```

> **Upgrade note:** bundles written by Tildr 0.3.3 or older may hold only links
> for managed files, not their content. On a machine that still has the files,
> run `tildr secret encrypt` and then `tildr sync`, so the bundle holds the content.

---

#### `tildr secret add`

Registers a sensitive file, adds it to `.gitignore`, removes it from Git tracking if necessary, and re-encrypts the full bundle.

```sh
tildr secret add ~/.ssh/id_rsa
tildr secret add ~/.gnupg/private-keys-v1.d/ABC123.key
```

Behavior:

* The file must exist in `$HOME`
* The relative path is added to `.tildr/encrypted-items`
* All registered files (including the newly added one) are packed and encrypted into `.tildr/encrypted.gpg` first, so the content is in the bundle before the file leaves Git
* The effective profile source path, such as `common/.ssh/id_rsa` or `profiles/linux/.ssh/id_rsa`, is appended to the root `.gitignore` so it is never committed
* If the file was already tracked by Git, `git rm --cached` is run to remove it from the index without deleting the file from disk. Tildr then warns that earlier commits remain readable in the Git history, so replace the secret if the repository was shared
* GPG will prompt for a passphrase (symmetric) or use the configured key (asymmetric) on encryption
* Auto-commits the repository when `git.auto_commit = true`

> **Important:** the file registered with `tildr secret add` must be from `$HOME`, not from the repository. The original file lives in `$HOME` and only the encrypted bundle lives in the repository.

---

#### `tildr secret rm`

Removes a file from the encrypted bundle.

```sh
tildr secret rm .ssh/id_rsa
tildr secret rm ~/.ssh/id_rsa
tildr secret rm $HOME/.ssh/id_rsa
```

Behavior:

* The relative path is removed from `.tildr/encrypted-items`
* If other files remain registered, the bundle is re-encrypted without the removed entry
* If no files remain, `.tildr/encrypted.gpg` is deleted from the repository
* The original file in `$HOME` is not touched
* Auto-commits the repository when `git.auto_commit = true`

---

#### `tildr secret list`

Lists all sensitive files currently registered in `.tildr/encrypted-items`.

```sh
tildr secret list
```

Output example:

```text
Sensitive files
---------------
  .ssh/id_rsa
  .ssh/id_rsa.pub
  .gnupg/private-keys-v1.d/ABC123.key
```

---

#### `tildr secret encrypt`

Manually re-encrypts all registered files into the bundle using their current content from `$HOME`.

```sh
tildr secret encrypt
```

Behavior:

* Reads all entries from `.tildr/encrypted-items`
* Packs the current content of each file from `$HOME` into a tar archive
* Encrypts the archive into `.tildr/encrypted.gpg`, replacing the previous bundle
* In symmetric mode, GPG may prompt for a passphrase depending on the agent cache state
* In asymmetric mode, GPG uses the configured key silently (subject to GPG Agent caching)
* Auto-commits the repository when `git.auto_commit = true`

Use this command after editing a registered sensitive file when you want to update the bundle manually. If you use `tildr sync`, re-encryption happens automatically before the push — so in a typical workflow, running `tildr secret encrypt` explicitly is optional.

---

#### `tildr secret status`

Shows the state of each registered file.

```sh
tildr secret status
tildr secret status --verify
tildr secret status --json
```

| Flag       | Description                                                          |
|------------|----------------------------------------------------------------------|
| `--verify` | Decrypt the bundle and compare the contents instead of the dates     |
| `--json`   | Print the result as JSON                                             |

Each file is reported as one of:

* **encrypted**: the bundle holds the current content
* **changed after it was encrypted**: the file in `$HOME` changed after the bundle was written; run `tildr secret encrypt`
* **not in HOME**: the file is missing; restore it with `tildr secret decrypt`
* **not in the bundle**: the file is registered but was not encrypted yet; run `tildr secret encrypt`

Behavior:

* Compares dates by default, so it does not need the passphrase
* `--verify` decrypts the bundle and compares contents; with it the changed state is reported as "differs from the bundle"
* Never shows the content of a file
* Exits with a non-zero status when a file needs attention

#### `tildr secret decrypt`

Decrypts the bundle and restores all registered files to their original locations in `$HOME`.

```sh
tildr secret decrypt
tildr secret decrypt --force
```

Options:

| Flag              | Short | Description                                           |
|-------------------|-------|-------------------------------------------------------|
| `--force`         | `-f`  | Replace local files that differ without asking        |

Behavior:

* Decrypts `.tildr/encrypted.gpg` using GPG — the encryption type (symmetric or asymmetric) is detected automatically from the bundle
* If local files in `$HOME` differ from the bundle, Tildr lists them and asks before replacing them. With `--force`, it replaces them without asking
* If you refuse, the local versions are kept and the other files are restored; the command reports how many local versions were kept
* If the bundle does not hold the content of a registered file, the command fails and names the files
* Extracts the archive into `$HOME`, restoring each file to its registered path
* In symmetric mode, GPG prompts for the passphrase via the system pinentry
* In asymmetric mode, GPG uses the private key silently (subject to GPG Agent caching)
* Files are extracted with relative paths — they always land correctly regardless of username

Use this command when you need to restore sensitive files manually, for example after running `tildr secret rm` or after setting up a new machine without going through `tildr import`.

---

### Integration with `tildr sync`

Before it fetches, `tildr sync` checks the bundle. It re-encrypts the bundle only when a registered file changed since the last encryption, so the remote bundle reflects your sensitive files. It does not re-encrypt when nothing changed.

If a registered file is missing from `$HOME`, `tildr sync` keeps the existing bundle and tells you to run `tildr secret decrypt`. `tildr sync --dry-run` does not re-encrypt.

`tildr mv` of a registered secret updates its registration and the bundle to the new path.

---

### Integration with `tildr import`

When `tildr import` is run and the cloned repository contains a `.tildr/encrypted.gpg` bundle, Tildr automatically decrypts it after applying symlinks.

* In symmetric mode, GPG prompts for the passphrase via the system pinentry
* In asymmetric mode, GPG uses the private key — which must already be available in the keyring at import time (e.g. restored by `tildr apply` if you manage `~/.gnupg` with Tildr)

If GPG is not installed at import time, Tildr warns but does not fail. You can decrypt later manually with `tildr secret decrypt` once GPG is available.

---

### GPG Agent and passphrase caching

GPG uses a background agent (`gpg-agent`) that caches credentials in memory for a period of time after the first successful use.

In **symmetric mode**, the agent caches the passphrase — after you enter it once, subsequent GPG operations including `tildr secret encrypt`, `tildr secret decrypt`, and the automatic re-encryption in `tildr sync` may not prompt for the passphrase again until the cache expires.

In **asymmetric mode**, the agent caches the private key passphrase if the key has one. Operations proceed silently while the cache is active.

Default cache duration is **600 seconds (10 minutes)**. You can configure it in `~/.gnupg/gpg-agent.conf`:

```text
default-cache-ttl 600
max-cache-ttl 7200
```

To force GPG to forget the cached passphrase immediately:

```sh
gpg-connect-agent reloadagent /bye
```

This behavior is managed entirely by GPG and the system pinentry — Tildr has no control over passphrase caching.

---

### Inspecting the bundle

To list the files inside the bundle without decrypting them to disk:

```sh
gpg --decrypt .tildr/encrypted.gpg 2>/dev/null | tar tv
```

This is useful to verify the bundle contents are correct before pushing to a remote repository.

---

### Typical secret management workflow

```sh
# Register sensitive files
tildr secret add ~/.ssh/id_rsa
tildr secret add ~/.ssh/id_rsa.pub

# Verify what is registered
tildr secret list

# Edit a registered file, then update the bundle
tildr secret encrypt

# Push everything including the updated bundle
tildr sync

# On a new machine after tildr import
tildr secret decrypt
```
