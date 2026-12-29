# Development Guide

This guide describes the current development workflow for **Tildr** and the supporting files that ship with the project.

---

## 1. Requirements

Make sure these tools are available locally:

- Rust `1.90.0`
- `cargo`
- `git`
- `make`
- `pandoc`

Optional but useful:

- `gzip` for compressed man pages
- `python3` when working on the Nautilus plugin
- Nautilus or Dolphin when testing file-manager integrations
- `shellcheck` for `make lint-scripts`
- `docker` or `podman` for `make lint-packages` and `make test-packages` (see [Packages](#8-packages))

Install Rust with:

```sh
curl --proto '=https' --tlsv1.2 -sSf https://rustup.rs | sh
```

Verify the toolchain:

```sh
rustc --version
cargo --version
rustup show active-toolchain
```

The repository includes `rust-toolchain.toml`, so `rustup` automatically selects the pinned toolchain and required components when commands run inside the project.

---

## 2. Repository Setup

Clone the repository and build it once:

```sh
git clone https://github.com/orbitbits/tildr.git
cd tildr
make build
```

The default development build runs `cargo build --locked`. It does not format files.

Enable the repository hooks if you want the same local guardrails used by maintainers:

```sh
git config core.hooksPath hooks
```

---

## 3. Daily Workflow

Typical local workflow:

```sh
make fmt
make check
```

Useful commands:

| Command                        | Purpose                                                      |
|--------------------------------|--------------------------------------------------------------|
| `make fmt`                     | Format the workspace                                         |
| `make fmt-check`               | Check formatting without changing files                      |
| `make clippy`                  | Run lints as CI errors                                       |
| `make test`                    | Run the workspace test suite with `--locked`                 |
| `make check`                   | Run format check, Clippy, and tests                          |
| `make build`                   | Build the workspace with `--locked`                          |
| `make release`                 | Sync docs version, generate man pages, check, and build      |
| `make docs-version`            | Sync `docs/site/<version>/*.md` front matter with `Cargo.toml`         |
| `make docs-version-check`      | Verify site docs version without changing files              |
| `make man`                     | Generate `man` pages into `docs/man/dist`                    |
| `make man-gz`                  | Generate and compress `man` pages                            |
| `cargo test -p tildr-commands` | Focus on the command crate                                   |
| `make audit`                   | Run `cargo audit` when installed                             |
| `make deny`                    | Run `cargo deny check` when installed                        |
| `make machete`                 | Run `cargo machete` when installed                           |
| `make dist`                    | Build the release binary into `dist/`                        |
| `make deb`, `make rpm`         | Build the DEB or RPM package from `dist/`                    |
| `make arch`                    | Build the Arch Linux package (`tildr`) in `dist/`            |
| `make packages`                | Build the DEB, RPM and Arch packages                         |
| `make lint-packages`           | Lint the packages with lintian, rpmlint and namcap, in containers |
| `make test-packages`           | Install and test the packages in clean containers            |
| `make lint-scripts`            | Run shellcheck on the packaging and release scripts          |
| `make aur`                     | Build the AUR package (`tildr-bin`) in `target/aur/`         |
| `make aur-publish`             | Show the AUR changes, ask, and push them to the AUR          |

When changing CLI behavior, keep these areas aligned:

- Rust implementation in `crates/`
- long-form documentation in `docs/site/<version>/*.md`
- manual sources in `docs/man/*.md`
- generated `man` pages in `docs/man/dist/*.1`

---

## 4. Commit Conventions

This project uses Conventional Commit-style messages, and the Git hooks enforce them.

Examples:

```sh
git commit -m "feat(sync): add conflict detection"
git commit -m "fix(doctor): compact git failure output"
git commit -m "docs: update man pages"
```

Allowed types in the hook:

- `feat`
- `fix`
- `docs`
- `style`
- `refactor`
- `test`
- `chore`
- `perf`
- `build`
- `ci`

The hook does not currently accept `revert` as a type. Use a normal type such as `fix` or `chore` unless the hook is updated.

---

## 5. Documentation and Man Pages

Tildr keeps two documentation tracks in the repository:

### `docs/site`

This directory contains the long-form Markdown documentation published on orbitbits.com, which downloads it at build time. Each published version has its own folder, `docs/site/<version>/` (for example `docs/site/0.3.3/commands.md`).

Each version folder contains these pages:

- `commands.md`
- `configuration.md`
- `index.md`
- `path-resolution.md`
- `plugins.md`
- `quick-start.md`
- `repository-model.md`
- `secret-management.md`
- `ignore-support.md`

Older version folders are history and are never edited. For a new Cargo version, `make docs-version` creates `docs/site/<version>/` by copying the latest version folder, then syncs the `version` and `permalink` front matter. `make docs-version-check` fails if the folder for the Cargo version is missing or out of sync.

These files are not generated by the current `Makefile`. They are maintained directly in the current version folder and should stay consistent with the manual pages under `docs/man/`.

### `docs/man`

This directory contains the Markdown sources for the Unix manual pages:

- `docs/man/tildr.md`
- `docs/man/tildr-commands.md`
- `docs/man/tildr-config.md`
- `docs/man/tildr-security.md`
- `docs/man/tildr-plugins.md`

### `docs/man/dist`

This directory contains the generated `man` page artifacts committed to the repository:

- `docs/man/dist/tildr.1`
- `docs/man/dist/tildr-commands.1`
- `docs/man/dist/tildr-config.1`
- `docs/man/dist/tildr-security.1`
- `docs/man/dist/tildr-plugins.1`

These files are generated from the Markdown sources with `pandoc`.

### Generate man pages

Recommended:

```sh
make docs-version
make man
```

This uses the `Makefile` rule:

```sh
pandoc -s -t man docs/man/<page>.md -o docs/man/dist/<page>.1
```

Release-style local build:

```sh
make release
```

Compressed output if needed:

```sh
make man-gz
```

### Documentation maintenance rules

When you change behavior, flags, output, or workflow:

1. Update the relevant Rust code.
2. Update `docs/man/*.md`.
3. Update `docs/site/<version>/*.md` when the long-form docs are affected.
4. Sync site documentation front matter with `make docs-version` after version bumps.
5. Regenerate `docs/man/dist/*.1` with `make man`.

This matters because the installers consume the generated files from `docs/man/dist`.

---

## 6. Git Hooks

Project hooks live in `hooks/`.

Enable them once per clone:

```sh
git config core.hooksPath hooks
```

### `hooks/commit-msg`

This hook validates the first line of the commit message.

It enforces:

```text
<type>(optional-scope): <message>
```

Examples accepted by the hook:

- `feat: add new feature`
- `fix(rm): correct unlink logic`
- `docs: update man pages`

### `hooks/pre-commit`

This hook runs:

```sh
make check
```

The check is intentionally non-mutating, so it supports split commits. Run `make fmt` explicitly when you want to rewrite formatting.

If you changed manual sources, regenerate the manual output yourself before committing:

```sh
make docs-version
make man
git add docs/man docs/man/dist docs/site/
```

### CI

Continuous integration is defined in:

- `.github/workflows/ci.yml`
- `.github/workflows/release.yml`

The CI workflow runs on Pull Requests and pushes to `main`.

It checks:

- `make check`
- `make docs-version-check`
- `make man`
- generated docs under `docs/site` and `docs/man/dist`

---

## 7. Installers

Installer scripts live in `tools/installers/`.

Files currently present:

- `tools/installers/linux.sh`
- `tools/installers/macos.sh`
- `tools/installers/README.md`

Important notes:

- these are the published copies, not development copies
- the OrbitBits website downloads `linux.sh` and `macos.sh` from the `main` branch at build time and publishes them at `orbitbits.com/tildr/`
- nothing is copied by hand, and a change on `main` is published without a release
- the site build fails if an installer is missing or empty, or if a `.sh` file has a syntax error

### Linux installer

`tools/installers/linux.sh` currently:

- downloads the correct release binary from GitHub Releases
- installs the binary into `/usr/local/bin`
- installs manual pages from `docs/man/dist`
- installs the license file
- verifies checksums when possible
- warns when Git is not installed
- attempts to install the Nautilus and Dolphin plugins when the environment supports them

### macOS installer

`tools/installers/macos.sh` currently:

- detects a Homebrew-style prefix
- installs the binary into the matching `bin` directory
- installs manual pages from `docs/man/dist`
- installs the license file
- verifies checksums with `shasum`
- warns when Git is not installed

### Why installer changes matter to development

If you rename binaries, move man pages, add new man pages, or change plugin locations, the installer scripts usually need to be updated too.

---

## 8. Packages

The Debian, RPM and Arch Linux packages are built from `packaging/` in this repository. The DEB and RPM packages replace the former `tildr-deb` and `tildr-rpm` repositories. Each package carries the release binary from `dist/`, so nothing is compiled again.

Files:

- `packaging/build.sh`: builds the DEB, RPM or Arch package (`build.sh deb`, `build.sh rpm` or `build.sh arch`)
- `packaging/check.sh`: lints the packages (lintian, rpmlint or namcap) and tests them in clean containers
- `packaging/smoke.sh`: checks an installed package, as root, inside a disposable container
- `packaging/aur.sh`: prepares and publishes the AUR package `tildr-bin`
- `packaging/deb/`, `packaging/rpm/`, `packaging/arch/`, `packaging/aur/`: control, spec, PKGBUILD and AUR templates

Local flow:

1. `make dist` builds `dist/tildr-<VERSION>-linux-x86_64`.
2. `make deb`, `make rpm`, `make arch` or `make packages` builds the packages in `dist/`. Each one runs `make dist` first.
3. `make lint-packages` and `make test-packages` check the packages with docker or podman. The tests install each DEB and RPM package in Debian 12 and 13, Ubuntu 22.04 and 24.04, and Fedora, install the Arch package in an Arch Linux container, then remove it.

`make deb`, `make rpm` and `make arch` use dpkg-deb, rpmbuild or makepkg when installed. Otherwise they build in a container.

Variables:

- `TILDR_PKGREL`: package revision, default `1`
- `TILDR_CONTAINER`: container program, default `docker`, then `podman`

### AUR

The AUR package `tildr-bin` is separate from the Arch Linux package `tildr` built by `make arch`. The two conflict, so only one of them can be installed.

`make aur` runs after the GitHub release of the version exists. It downloads the binary and the source archive of the release, writes `PKGBUILD` and `.SRCINFO` to `target/aur/`, and builds the package with `makepkg`. Run it on Arch Linux, not as root.

`make aur-publish` shows the changes to the AUR repository, asks for confirmation, and pushes them. Nothing is pushed without that confirmation.

---

## 9. Plugins

File-manager plugins live in `tools/plugins/`.

Files currently present:

- `tools/plugins/nautilus/tildr.py`
- `tools/plugins/dolphin/tildr.desktop`

### Nautilus plugin

`tools/plugins/nautilus/tildr.py` is a Python extension for `nautilus-python`.

Current behavior:

- shows a `Tildr` submenu for supported selections
- exposes `Add`, `Unlink`, and `Restore`
- converts selected files to paths relative to the user home directory
- invokes the CLI directly with:
  - `tildr add ...`
  - `tildr unlink ...`
  - `tildr restore ...`

### Dolphin plugin

`tools/plugins/dolphin/tildr.desktop` is a KDE service menu.

Current behavior:

- adds a `Tildr` submenu in Dolphin
- exposes `Add`, `Unlink`, and `Restore`
- passes the selected file list directly to Tildr using `%F`

### Plugin development notes

When changing command names, argument handling, or multi-file support in the CLI, verify whether the plugin launchers still match the expected command line.

The plugin behavior is documented publicly, so related documentation should also be kept in sync:

- `docs/site/<version>/plugins.md`
- `docs/man/tildr-plugins.md`

---

## 10. Release Notes

Release automation is defined in:

- `.github/workflows/release.yml`

Current workflow responsibilities include:

- running tests
- generating `docs/man/dist` with the pinned Pandoc version
- generating and committing `CHANGELOG.md` with `git-cliff`
- building the Linux binary on `ubuntu-22.04`, so it runs on systems with an older glibc (2.35)
- building and installing the DEB, building the RPM, and building the Arch package and installing it in a container
- building macOS binaries
- generating checksums for all binary artifacts
- signing release artifacts
- publishing GitHub Releases after every platform build is ready
- sending the DEB, RPM and Arch packages to `orbitbits/packaging` (needs the secret `ORBITBITS_PACKAGING_TOKEN`)
- asking `orbitbits.com` to rebuild (needs the secret `ORBITBITS_SITE_TOKEN`)

The DEB, RPM and Arch packages are not GitHub release assets. The AUR package is not part of the workflow: run `make aur` and `make aur-publish` by hand after the release.

The release workflow prepares one release commit before tagging. That commit contains the generated changelog and man pages, so GitHub's automatic source archives include those files. The expected release assets are:

- `tildr-<VERSION>-linux-x86_64`
- `tildr-<VERSION>-macos-aarch64`
- `tildr-<VERSION>-macos-x86_64`
- `SHA256SUMS`
- `SHA256SUMS.sig`
- GitHub's automatic source `zip`
- GitHub's automatic source `tar.gz`

If you change release artifact names, supported targets, or documentation packaging, review this workflow together with the installer scripts.

---

## 11. Project Layout

High-level structure:

```text
tildr/
├── crates/             # Workspace crates
├── docs/
│   ├── man/            # Man-page Markdown sources + dist output
│   └── site/           # Long-form Markdown documentation
├── hooks/              # Git hooks used by contributors
├── packaging/          # DEB, RPM, Arch and AUR packaging scripts and templates
├── tools/
│   ├── installers/     # Linux/macOS installer scripts
│   └── plugins/        # File-manager integrations
├── tildr/              # Binary crate entrypoint
├── Makefile            # Local build and doc-generation commands
├── DEVELOPMENT.md      # This guide
└── .github/workflows/  # CI and release automation
```

---

See also:

- [CONTRIBUTING.md](CONTRIBUTING.md)
- [docs/man/README.md](docs/man/README.md)
- [tools/installers/README.md](tools/installers/README.md)
