---
layout: doc
part: 0
section: Quick Start
menu: tildr
version: "0.1.0"
doc_product: tildr
logo: https://raw.githubusercontent.com/orbitbits/tildr/refs/heads/main/.github/brand/logo-text/compact/tildr-variation-3.svg
title: Quick Start
description: Install and start using Tildr in minutes.
date: 2026-04-18 17:59:04 -0300
tags: [Rust, CLI, Declarative, Dotfiles, Synchronization, Reproducible]
permalink: /tildr/documentation/0.1.0/quick-start/
---

## Quick Start

### Installation

**Linux — script (any distro):**

```sh
curl -fsSL https://orbitbits.com/tildr/linux.sh | sh
```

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

**Arch Linux — AUR (yay):**

```sh
yay -S tildr-bin
```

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

---

### First setup

```sh
# Initialize the Tildr repository
tildr init

# Add a file to manage
tildr add .bashrc

# Add a directory (traversed recursively)
tildr add .config/nvim

# Check the state of managed files
tildr status

# See what is in the repository
tildr list

# Verify the setup
tildr doctor
```

---

### Everyday workflow

```sh
# Apply repository state to $HOME (repairs symlinks)
tildr apply

# Check for drift
tildr status

# See Git changes inside the repository
tildr git status

# Sync with a remote (bidirectional pull/push)
tildr sync
```

That is all you need to get started. See the [Command Reference](/tildr/documentation/commands/) for detailed usage of each command.
