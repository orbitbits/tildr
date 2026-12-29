---
title: TILDR-CONFIG
section: 1
header: User Commands
footer: Tildr
date: 2026
---

# NAME

tildr-config — configuration reference for Tildr

# SYNOPSIS

`~/.config/tildr/config.toml`

# DESCRIPTION

Tildr stores its user configuration in TOML format at `~/.config/tildr/config.toml`.

If the XDG config directory is unavailable, Tildr falls back to `$HOME/.config/tildr/config.toml`.

The config file is created by **tildr init**. It can also be updated by **tildr import**, by **tildr config set**, and when Tildr saves a selected GPG key. **tildr config get** *[key]*, **tildr config set** *\<key\> \<value\>* and **tildr config path** work before **tildr init**. **set** rewrites `config.toml`, so comments in the file are lost. An empty value clears `git.enable`, `core.file_manager`, `git.sync_remote`, `git.sync_branch` and `crypto.gpg_key`.
If the file does not exist at startup, all default values are applied silently.

# CONFIGURATION SECTIONS

## [core]

The `[core]` section controls general Tildr behavior.

**core.repo**
:   Repository path used by the CLI. Accepts `~/...`, `$HOME/...`, or an absolute path inside `$HOME`.
    The repository must be inside `$HOME` and cannot be `$HOME` itself.
    Default: `~/.dotfiles`

    Example:
    ```toml
    [core]
    repo = "~/.dotfiles"
    ```

**core.search_threshold**
:   Number of managed files above which interactive pickers show a search/filter step before
    the selection list. Type a fragment to filter by fuzzy match, or press enter to skip.
    Default: `15`

    Example:
    ```toml
    [core]
    search_threshold = 20
    ```

**core.color**
:   When `false`, disables all colored output by setting `NO_COLOR=1` before dispatch.
    The `NO_COLOR` environment variable is also respected regardless of this setting.
    Default: `true`

    Example:
    ```toml
    [core]
    color = false
    ```

**core.file_manager**
:   Optional file manager executable used when Tildr opens a directory. When empty or unset,
    Tildr uses the system default file manager. On Linux, that usually means the XDG
    `inode/directory` association.
    Default: empty

    Example:
    ```toml
    [core]
    file_manager = "nautilus"
    ```

    This setting is used by **tildr open**. Interactive file pickers, such as
    **tildr add** with no path, are handled by the platform file picker backend and
    do not use this setting.

## [git]

The `[git]` section controls Git integration.

**git.available**
:   Whether Git was detected by **tildr init**. Written automatically by Tildr and used by
    Git-aware commands such as **sync**, **git status**, and auto-commit flows.
    Default when no config exists: `true`

    This value is updated automatically when you run `tildr init`.

**git.enable**
:   Optional manual override. When explicitly set to `false`, Tildr skips auto-commit, `tildr init` does not run `git init`, and `tildr sync` stops with an error, even if Git is installed and `git.available = true`. `tildr git` still runs Git commands in the repository.
    Default: unset

    Example:
    ```toml
    [git]
    enable = false
    ```

**git.auto_commit**
:   When `true`, Tildr automatically runs `git add -A` and `git commit` after **add**,
    **restore**, **del**, **mv**, **secret**, **exclude**, **group**, and **profile**.
    It also commits pending repository changes before **sync** fetches, pulls, merges, or pushes.
    Does not affect **apply**, **unlink**, **git**, or read-only commands.
    Default: `true`

    Example:
    ```toml
    [git]
    auto_commit = true
    ```

**git.sync_remote**
:   Remote used by **tildr sync** when the current branch has no Git upstream configured.
    Default: unset

    Example:
    ```toml
    [git]
    sync_remote = "origin"
    ```

**git.sync_branch**
:   Remote branch used with `git.sync_remote`. When unset, **tildr sync** uses the current local branch name.
    Default: unset

    Example:
    ```toml
    [git]
    sync_remote = "origin"
    sync_branch = "main"
    ```

    Resolution order for **tildr sync**:

    1. Use the current branch's Git upstream when it exists.
    2. Otherwise, use `git.sync_remote` from config.
    3. Use `git.sync_branch` when set, or the current local branch name when it is empty.
    4. Stop with a configuration hint when no upstream exists and `git.sync_remote` is empty.

    Recommended configuration for repositories that do not set an upstream locally:

    ```toml
    [git]
    auto_commit = true
    sync_remote = "origin"
    sync_branch = "main"
    ```

    With this configuration, **tildr sync** can commit local changes, fetch the remote branch,
    pull or merge remote changes when possible, reapply the effective profile, re-encrypt
    registered secrets before pushing, and push the result back to the remote.

## [crypto]

The `[crypto]` section controls GPG encryption for sensitive files.

**crypto.mode**
:   Encryption mode used by **tildr secret**. Accepted values:

    `symmetric` — passphrase-only encryption using GPG symmetric AES-256. No key pair required.
    The same passphrase must be used to decrypt on any machine.

    `asymmetric` — encryption using an existing GPG key pair. The recipient is set via
    `crypto.gpg_key`. Decryption uses the private key and requires no additional passphrase
    (subject to GPG Agent caching).

    Default: `symmetric`

    Example:
    ```toml
    [crypto]
    mode = "symmetric"
    ```

**crypto.gpg_key**
:   GPG key ID or email address used when `crypto.mode = "asymmetric"`. When empty, Tildr
    prompts interactively on first use and saves the chosen key to this field automatically.
    Ignored when `crypto.mode = "symmetric"`.
    Default: empty

    Example:
    ```toml
    [crypto]
    mode = "asymmetric"
    gpg_key = "user@example.com"
    ```

# FULL EXAMPLE

```toml
[core]
repo = "~/.dotfiles"
search_threshold = 15
color = true
# file_manager = "nautilus"

[git]
available = true
auto_commit = true
sync_remote = "origin"
sync_branch = "main"

[crypto]
mode = "symmetric"
# gpg_key = "user@example.com"   # only used when mode = "asymmetric"
```

# PATH RESOLUTION RULES

Most path arguments to Tildr commands are interpreted relative to `$HOME`.

- `tildr add .config/nvim/init.lua` resolves to `$HOME/.config/nvim/init.lua`
- `tildr add ~/notes/todo.md` resolves via the home shorthand
- Absolute paths are accepted only if they still point inside `$HOME`

For `tildr init --repo`, the path may be provided as:

- `~/...` for a home-relative path
- An absolute path inside `$HOME`
- A relative path resolved from the current working directory, which must end up inside `$HOME`

# IGNORE SUPPORT

Tildr supports a repository-level `.tildrignore` file for excluding paths from repository scans.

- The file must live at the root of the Tildr repository
- Ignore rules are applied when scanning repository contents
- Patterns follow gitignore-style matching semantics

Example:

```
*.log
cache/
.DS_Store
```

# INTERNALLY EXCLUDED PATHS

During repository scans, Tildr always excludes the following entries regardless of `.tildrignore`:

- `.git`
- Root `.gitignore`
- Root `.tildrignore`
- `.tildr/` — internal directory containing all Tildr configuration files
- `.DS_Store`
- `Thumbs.db`
- `.gitkeep`
- Files ending in `.tmp`
- Files ending in `.swp`
- Files ending in `~`

The root control files are context-sensitive. Files named `.gitignore` or
`.tildrignore` under `common/` or `profiles/<name>/` are managed HOME dotfiles.
Files ending in `.bak` can also be managed; add `*.bak` to `.tildrignore` to
exclude them explicitly.

# ENVIRONMENT VARIABLES

**NO_COLOR**
:   When set, disables all colored output regardless of `core.color` config.

**VISUAL**
:   Editor used by `tildr edit`. Checked first. The variable may include arguments, such as `code --wait`.

**EDITOR**
:   Editor used by `tildr edit` if `$VISUAL` is not set. Falls back to `nano`.

**PAGER**
:   Pager used by `tildr cat --less` and `tildr status --less`. Falls back to `less -RFX`.

# FILES

**~/.config/tildr/config.toml**
:   User configuration file.

**~/.config/tildr/approved-hooks.json**
:   Hooks approved on this machine, with their exact commands. It is kept outside the repository, so a commit cannot approve its own hooks.

**~/.dotfiles/.tildr/**
:   Internal Tildr directory containing encrypted-items, encrypted.gpg, groups.json, hooks.json, profiles.json, and local.json (this machine's profile choice and links, not committed).

**~/.dotfiles/.tildrignore**
:   User-defined ignore patterns.

# SEE ALSO

**tildr(1)**, **tildr-commands(1)**, **tildr-security(1)**, **tildr-plugins(1)**

# AUTHORS

Maintained by the Tildr contributors.
Source code and issue tracker: <https://github.com/orbitbits/tildr>
