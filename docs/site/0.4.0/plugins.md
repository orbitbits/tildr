---
layout: doc
part: 6
section: Integrations
menu: tildr
version: "0.4.0"
doc_product: tildr
logo: https://raw.githubusercontent.com/orbitbits/tildr/refs/heads/main/.github/brand/logo-text/compact/tildr-variation-3.svg
title: File Manager Plugins
description: Context menu integration for Nautilus and Dolphin, to add, unlink and restore managed files.
date: 2026-04-18 17:59:04 -0300
tags: [Rust, CLI, Declarative, Dotfiles, Synchronization, Reproducible]
permalink: /tildr/documentation/0.4.0/plugins/
---

## Plugins

This page describes the file manager plugins that add Tildr actions to the
context menu of Nautilus (GNOME Files) and Dolphin (KDE). The plugins run the
same commands as the terminal, so they follow the same rules and limits.

---

### Nautilus

Integration with Nautilus (GNOME Files) is done via **nautilus-python**,
a Python extension API that adds custom items to the context menu. The plugin
needs the Nautilus 4.1 extension API.

#### Requirements

| Distribution | Package |
|--------------|---------|
| Arch Linux | `python-nautilus` |
| Debian / Ubuntu / Mint | `python3-nautilus` |
| Fedora | `nautilus-python` |

Install with your package manager:

```sh
# Arch Linux
sudo pacman -S python-nautilus

# Debian/Ubuntu
sudo apt install python3-nautilus

# Fedora
sudo dnf install nautilus-python
```

#### Features

* Context menu with the items **Tildr → Add File**, **Unlink File** and **Restore File**
* Supports single and multiple file selection
* Available only for files and symlinks (not directories)
* Only appears inside the user's home directory (`~/`)

#### Installation Paths

| Installation | Location |
|--------------|----------|
| DEB, RPM and Arch packages | `/usr/share/nautilus-python/extensions/tildr.py` (system-wide) |
| `linux.sh` installer | System-wide Nautilus extension |
| Manual | `~/.local/share/nautilus/python-extensions/tildr.py` |

#### Manual Installation

```sh
mkdir -p ~/.local/share/nautilus/python-extensions
curl -fsSL https://raw.githubusercontent.com/orbitbits/tildr/main/tools/plugins/nautilus/tildr.py \
  -o ~/.local/share/nautilus/python-extensions/tildr.py
nautilus -q
```

The file does not need to be executable.

#### Restart Nautilus

After installation, restart Nautilus:

```sh
nautilus -q
```

Or log out and log back in.

#### Troubleshooting

**Plugin not appearing in context menu:**

1. Verify the plugin is installed:
   ```sh
   ls -la ~/.local/share/nautilus/python-extensions/tildr.py
   ```

2. Check Nautilus version:
   ```sh
   nautilus --version
   ```

3. Restart Nautilus:
   ```sh
   nautilus -q
   ```

4. Check for errors in the terminal, after stopping Nautilus:
   ```sh
   nautilus -q
   NAUTILUS_PYTHON_DEBUG=misc nautilus
   ```

---

### Dolphin

Integration with Dolphin (KDE) is done via **KIO Service Menus**,
a `.desktop` file mechanism that adds custom actions to the context menu.
No additional dependencies are required beyond Dolphin itself.

#### Features

* Context menu with the items **Tildr → Add**, **Unlink** and **Restore**
* Supports single and multiple file selection
* Available for files and symlinks, also outside `$HOME`; Tildr refuses those files

#### Installation Paths

| Installation | Location |
|--------------|----------|
| DEB, RPM and Arch packages | `/usr/share/kio/servicemenus/tildr.desktop` (system-wide) |
| `linux.sh` installer | `~/.local/share/kio/servicemenus/tildr.desktop` |
| Manual | `~/.local/share/kio/servicemenus/tildr.desktop` |

#### Manual Installation

```sh
mkdir -p ~/.local/share/kio/servicemenus
curl -fsSL https://raw.githubusercontent.com/orbitbits/tildr/main/tools/plugins/dolphin/tildr.desktop \
  -o ~/.local/share/kio/servicemenus/tildr.desktop
chmod +x ~/.local/share/kio/servicemenus/tildr.desktop
```

KDE requires the executable bit on service menus in your home directory.

#### Restart Dolphin

Close Dolphin and open it again. The new menu appears on the next start.

#### Troubleshooting

**Plugin not appearing in context menu:**

1. Verify the desktop file is installed:
   ```sh
   ls -la ~/.local/share/kio/servicemenus/tildr.desktop
   ```

2. Check the desktop file syntax:
   ```sh
   cat ~/.local/share/kio/servicemenus/tildr.desktop
   ```

3. Close Dolphin and open it again.

**Desktop file validation:**

```sh
desktop-file-validate ~/.local/share/kio/servicemenus/tildr.desktop
```

---

### Automatic Installation

The Tildr installer script (`linux.sh`) installs the Nautilus plugin system-wide and the Dolphin plugin in your home directory, when the respective file manager is detected on the system:

```sh
curl -fsSL https://orbitbits.com/tildr/linux.sh | sh
```

If the file manager is not installed at the time of Tildr installation,
you can install the plugin manually at any time using the commands above.

---

### Plugin Limitations

| Feature | Nautilus | Dolphin |
|---------|----------|---------|
| **Add** | Yes | Yes |
| **Unlink** | Yes | Yes |
| **Restore** | Yes | Yes |
| **Directories** | No | No |
| **Outside $HOME** | Not shown | Shown, but Tildr refuses the file |
| **Multiple selection** | Yes | Yes |

---

### Disabling Plugins

Removing a plugin with `rm` applies only to manual installs. Packaged plugins are
removed with the package manager.

**Nautilus (manual install):**

```sh
rm ~/.local/share/nautilus/python-extensions/tildr.py
nautilus -q
```

**Dolphin (manual install):**

```sh
rm ~/.local/share/kio/servicemenus/tildr.desktop
```

Close Dolphin and open it again to apply the change.

---

### Alternative File Managers

If your file manager is not supported by a native plugin, you can:

1. Use the CLI directly (`tildr add`, `tildr unlink`, `tildr restore`)
2. Create a custom integration using the Tildr CLI
3. Request support by opening an issue on the [GitHub repository](https://github.com/orbitbits/tildr/issues)
