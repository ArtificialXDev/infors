# 🧠 infors

**System information for your terminal — a fastfetch / neofetch alternative written in Rust.**

[![CI](https://github.com/Unanimous-Inc/infors/actions/workflows/ci.yml/badge.svg)](https://github.com/Unanimous-Inc/infors/actions/workflows/ci.yml)
[![MSRV](https://img.shields.io/badge/MSRV-1.88-blue)](Cargo.toml)
[![crates.io](https://img.shields.io/crates/v/infors?label=crates.io)](https://crates.io/crates/infors)

<table>
  <tr>
    <td align="center" valign="bottom" width="260">
      <a href="assets/Aura.png"><img src="assets/Aura.png" width="240" alt="infors on EndeavourOS under a purple terminal palette"></a><br>
      <sub><b>Aura</b> palette · EndeavourOS</sub>
    </td>
    <td align="center" valign="bottom" width="260">
      <a href="assets/TokyoNight.png"><img src="assets/TokyoNight.png" width="240" alt="infors on EndeavourOS under the Tokyo Night palette"></a><br>
      <sub><b>Tokyo Night</b> palette · EndeavourOS</sub>
    </td>
    <td align="center" valign="bottom" width="260">
      <a href="assets/windows.jpg"><img src="assets/windows.jpg" width="240" alt="infors on Windows 11 with a custom ASCII logo"></a><br>
      <sub><b>Windows 11</b> · custom logo</sub>
    </td>
  </tr>
</table>

infors prints the machine it is running on — distro and kernel, CPU and GPUs, memory, disks, shell,
desktop, battery — next to an ASCII logo, in one screen of terminal output. It covers the ground
`fastfetch` and `neofetch` cover, as a single Rust binary rather than a shell script calling a dozen
system tools.

- **Nine bundled colour themes, plus your own.** `--theme nord` picks one, `--list-themes` previews
  them all, and any `*.jsonc` file in `~/.config/infors/themes` becomes a theme — labels, values,
  separators and the logo recolour together.
- **50 distributions** detected from `/etc/os-release` (with `lsb-release`, OpenWrt and Termux
  fallbacks), each with its own logo, including the Ubuntu flavours, Mint, Pop!_OS, Kali, the RHEL
  family, openSUSE, Alpine, NixOS, Gentoo, Void and SteamOS.
- **Linux, Windows, macOS and FreeBSD backends** built on each platform's own APIs — registry and
  DXGI on Windows, `sw_vers`/`pmset` on macOS, `pciconf`/`sysctl` on FreeBSD. FreeBSD is
  cross-compiled and linted in CI, but no runner executes it.
- **One 1.3 MB binary** on x86_64 Linux, with no daemon and no service to run; the JSONC config is
  generated on first run and validated with `infors config check`.
- **Six shell completions** — bash, zsh, fish, PowerShell, Nushell and Elvish — generated from the
  same option table that renders `--help`.
- **Scriptable**: `--json` output with a published JSON Schema, `--timing` per-module timings, and
  piped logo input such as `fortune | cowsay | infors`.

## 📦 Install

```bash
cargo install infors          # Rust 1.88 (MSRV) or newer
```

Every release also publishes prebuilt binaries on the
[Releases page](https://github.com/Unanimous-Inc/infors/releases):

| Platform | File to download |
| --- | --- |
| Debian / Ubuntu | `infors-2.1.0-debian-x86_64.deb`, `infors-2.1.0-debian-aarch64.deb` |
| Fedora / RHEL / CentOS | `infors-2.1.0-rhel-x86_64.rpm` |
| Other Linux | `infors-2.1.0-linux-x86_64.tar.gz`, `infors-2.1.0-linux-aarch64.tar.gz` |
| Windows | `infors-2.1.0-windows-x86_64.zip` (a bare `.exe` is attached too) |

Building from source needs Rust 1.88, the crate's MSRV:

```bash
git clone https://github.com/Unanimous-Inc/infors.git
cd infors
cargo build --release        # binary at target/release/infors
```

Homebrew, winget and the AUR are **not published yet** — there is no `brew install infors`,
`winget install infors` or `yay -S infors` to point at today. Per-platform packaging details, the
Nix flake, the Docker image and the fully static musl build are under
[Installation](#-installation).

## 💬 Feedback & Issues

Found a bug? Got a feature idea?  
Head over to the [issues](https://github.com/Unanimous-Inc/infors/issues)!

## 📚 Table of Contents

- [🧠 infors](#-infors)
  - [📦 Install](#-install)
  - [💬 Feedback \& Issues](#-feedback--issues)
  - [📚 Table of Contents](#-table-of-contents)
  - [🚀 Features](#-features)
  - [🖥️ Supported platforms](#️-supported-platforms)
  - [🎨 Themes](#-themes)
    - [Theme screenshots](#theme-screenshots)
    - [Your own themes](#your-own-themes)
  - [▨ Packaging Status](#-packaging-status)
  - [📦 Installation](#-installation)
    - [Arch Linux: no AUR package yet](#arch-linux-no-aur-package-yet)
    - [Homebrew and winget: not published yet](#homebrew-and-winget-not-published-yet)
    - [Install on Debian / Ubuntu (via .deb)](#install-on-debian--ubuntu-via-deb)
    - [Install on Fedora / RHEL (via .rpm)](#install-on-fedora--rhel-via-rpm)
    - [Install on other Linux distros (via tarball)](#install-on-other-linux-distros-via-tarball)
    - [Install on Windows (via .zip)](#install-on-windows-via-zip)
    - [Install from crates.io](#install-from-cratesio)
    - [🛠️ Manual Installation (Build from Source)](#️-manual-installation-build-from-source)
    - [Other ways to install](#other-ways-to-install)
      - [Nix (flake)](#nix-flake)
      - [Docker](#docker)
      - [Fully static binary](#fully-static-binary)
  - [📥 Using Piped Input](#-using-piped-input)
  - [⚙️ Configuration](#️-configuration)
    - [flags section](#flags-section)
    - [modules array](#modules-array)
    - [How to Edit](#how-to-edit)
    - [Config workflow](#config-workflow)
  - [💽 Caching](#-caching)
    - [Managing the cache](#managing-the-cache)
  - [🎯 Roadmap](#-roadmap)
  - [🤝 Contributing](#-contributing)
  - [☕ Support infors](#-support-infors)
  - [📄 License](#-license)
  - [💡 Inspiration](#-inspiration)


## 🚀 Features

- ⚡ Blazing fast startup thanks to Rust
- 🎨 Customizable output layout with colorized terminal output
- 🧩 Modular design — enable or disable components via config
- 💾 Smart defaults but easily extendable
- 📦 Detects installed packages, shell, GPU, DE/WM, and more
- 🖼️ Custom ASCII art support and override via config
- 🎨 Supports theme-based color profiles (`ascii_colors=distro`, etc.)
- 🎨 Nine bundled color themes plus your own `themes/*.jsonc` files via `--theme <name>` and `--list-themes` — labels, values, and the logo recolor together
- 🔌 Single JSONC config: `~/.config/infors/config.jsonc`
- 🧵 Accepts piped ASCII input — use `fortune | cowsay | infors` for dynamic text logos
- 🍩 `--donut` easter egg: spin your ASCII logo as a 3D donut in the terminal
- 🧾 `--json` output, shell completions for bash/zsh/fish/powershell/nushell/elvish, and a JSON Schema for editor autocomplete
- 🛠️ `infors config path|init|check|edit|show|schema` — find, validate, and see exactly what your config resolves to
- 💽 Optional on-disk cache for slow collectors (`--no-cache`, `--refresh`, `--cache-dir`) plus `--timing` per-module profiling
- 🧹 `infors cache stats|prune|clear` — see what is cached, reclaim what is stale, and bound the directory with `cache.max_bytes`
- 🧩 20+ extra modules: swap, local IP, timezone, BIOS, boot mode, virtualization, GPU driver, battery time and more
- 🖥️ Runs on Linux, Windows, macOS and FreeBSD — see [Supported platforms](#️-supported-platforms)



## 🖥️ Supported platforms

| Platform | Modules | Verified in CI |
| --- | --- | --- |
| Linux | Full set: distro detection (Arch, Debian/Ubuntu, Fedora/RHEL, Alpine, NixOS, openSUSE, Void, Gentoo and many more), WM/DE, theme, resolution, battery, packages | `ubuntu-latest` |
| Windows | Full set via the registry and DXGI: edition, build, CPU, GPU, memory, disks, battery, shell | `windows-latest` |
| macOS (11 Big Sur and newer) | Full set: `sw_vers`-equivalent distro and codename, model identifier, CPU/cores/clock, memory, disks, GPUs, battery via `pmset`, Homebrew and MacPorts counts, Aqua/Quartz, CoreGraphics resolution | `macos-latest` |
| FreeBSD | Full set: OS/kernel, SMBIOS model, CPU, memory, disks, GPUs via `pciconf`, ACPI battery, `pkg` count | Not run in CI — cross-compiled and linted from Linux against `x86_64-unknown-freebsd`; GitHub hosts no FreeBSD runner |
| WSL | The Linux build; the `wsl` extra module reports the Windows build behind it | Linux CI leg |

Platform notes:

- No CPU temperature on macOS or FreeBSD — neither exposes it without root.
- Apple Silicon has no `hw.cpufrequency`, so the CPU clock is shown on Intel Macs only.
- The macOS `model` line is the model identifier (for example `MacBookPro18,3`).
- A module that cannot exist on a platform renders `Unknown` / `No Battery found` instead of failing, and every external command is time-boxed so a broken system cannot hang infors.


## 🎨 Themes

infors ships nine color themes that recolor labels, values, separators, and the ASCII logo
together, so a whole layout can match your desktop instead of only the logo palette.

```bash
infors --list-themes           # preview every theme, marked bundled or user
infors --theme nord            # use a theme for this run
infors --no-theme              # ignore config/CLI themes, use the built-in default
```

Bundled themes: `default`, `catppuccin-mocha`, `catppuccin-latte`, `gruvbox-dark`, `nord`,
`tokyo-night`, `dracula`, `solarized-dark`, `monochrome`.

Set a theme permanently with the top-level `theme` key in `config.jsonc`:

```jsonc
{
    "theme": "catppuccin-mocha",
    "flags": { "ascii_colors": "distro" }
}
```

Order of precedence, highest first: `--no-theme`, `--theme <name>`, the config `theme` key, then
`default`. `default` is exactly the pre-theme behavior — terminal colors from the distro palette.

A theme supplies the ASCII palette only while `ascii_colors` stays `distro`. Any explicit
`ascii_colors` value (a distro name or a list such as `"1,2,3,4"`) still wins for the logo, while
labels and values follow the theme. `NO_COLOR`, `--no-color`, and `--plain` strip all theme colors
exactly as they did before, and `--json` output is unaffected.

Custom layouts can use the theme roles directly: `${title}`, `${label}`, `${value}`, `${accent}`,
`${key}`, `${separator}`, `${error}`, and `${warn}`.

### Theme screenshots

No screenshot in this repository shows a bundled theme yet, so there is no theme-by-theme gallery
here to point at:

| Bundled theme | Screenshot that shows it |
| --- | --- |
| `default`, `catppuccin-mocha`, `catppuccin-latte`, `gruvbox-dark`, `nord`, `tokyo-night`, `dracula`, `solarized-dark`, `monochrome` | None yet |

The captures in `assets/` were taken before 2.1.0 added themes. `Aura.png`, `TokyoNight.png` and
`SandStorm.png` are the same EndeavourOS output under three terminal colour profiles — the file name
is the profile, not a bundled theme, so `TokyoNight.png` is not `--theme tokyo-night`. Run
`infors --list-themes` to print every bundled and user theme with a live swatch in your own terminal.

What the existing captures do show, all full size behind the thumbnails:

<table>
  <tr>
    <td align="center" valign="bottom" width="200">
      <a href="assets/SandStorm.png"><img src="assets/SandStorm.png" width="176" alt="infors on EndeavourOS under a sand-coloured terminal palette"></a><br>
      <sub><b>SandStorm</b> palette</sub>
    </td>
    <td align="center" valign="bottom" width="200">
      <a href="assets/custom.jpg"><img src="assets/custom.jpg" width="176" alt="infors with a custom ASCII logo and custom row layout on Arch in WSL 2"></a><br>
      <sub><b>Custom logo</b> · Arch on WSL 2</sub>
    </td>
    <td align="center" valign="bottom" width="200">
      <a href="assets/cowsay.jpg"><img src="assets/cowsay.jpg" width="176" alt="infors rendering a cowsay ASCII logo piped in from fortune"></a><br>
      <sub><b>Piped logo</b> · <code>fortune | cowsay | infors</code></sub>
    </td>
    <td align="center" valign="bottom" width="200">
      <a href="assets/windows.jpg"><img src="assets/windows.jpg" width="176" alt="infors on Windows 11 with a custom ASCII logo"></a><br>
      <sub><b>Windows 11</b> · custom logo</sub>
    </td>
  </tr>
</table>

### Your own themes

Drop a `.jsonc` file into the themes directory and it becomes a theme you can pass to `--theme` or
the `theme` config key:

| Platform | Themes directory |
| --- | --- |
| Linux / BSD | `$XDG_CONFIG_HOME/infors/themes` (usually `~/.config/infors/themes`) |
| Windows | `%APPDATA%\infors\themes` |

Set `INFORS_THEMES_DIR` to scan a different directory instead (handy for portable installs and
dotfile managers).

Each file holds one palette with the same fields as the bundled themes. The file name without
`.jsonc` is the theme name unless the file sets `name`. JSONC lets you write `\x1b` for ESC, so
colors stay readable. `assets/example-theme.jsonc` is a fully commented starting point:

```jsonc
{
    "name": "nord-ish",                  // optional; defaults to the file name
    "description": "Nord-derived blues", // optional; shown by --list-themes
    "palette": {
        "title":     "\x1b[1;38;5;110m",
        "label":     "\x1b[38;5;109m",
        "value":     "\x1b[0;38;5;254m",
        "accent":    "\x1b[38;5;139m",
        "key":       "\x1b[38;5;109m",
        "separator": "\x1b[38;5;240m",
        "error":     "\x1b[38;5;131m",
        "warn":      "\x1b[38;5;186m",
        "ascii": ["\x1b[38;5;109m", "\x1b[38;5;110m", "\x1b[38;5;144m", "\x1b[38;5;186m",
                  "\x1b[38;5;139m", "\x1b[38;5;131m", "\x1b[38;5;254m", "\x1b[38;5;240m"]
    }
}
```

- **Precedence.** A user file wins over a bundled theme with the same name, so `nord.jsonc`
  replaces `nord` for both `--theme nord` and the config key. `--no-theme` still forces the
  built-in `default`.
- **Partial palettes.** Any color you omit falls back to the default palette, and infors prints one
  warning on stderr naming the missing fields, so a work-in-progress theme still renders.
- **Broken files.** A file that is not UTF-8, is not valid JSONC, or has a field with the wrong type
  is reported with the file name, the field and the expected type, then skipped; asking for that
  theme falls back to `default` instead of aborting the run.
- **Source column.** `--list-themes` marks every row `bundled` or `user`, and the name and swatch
  columns stay aligned.

---

## ▨ Packaging Status

| Platform | Package | Where |
| --- | --- | --- |
| Debian / Ubuntu | `.deb` (x86_64, aarch64) | [Releases](https://github.com/Unanimous-Inc/infors/releases) |
| Fedora / RHEL / CentOS | `.rpm` (x86_64) | [Releases](https://github.com/Unanimous-Inc/infors/releases) |
| Other Linux | `.tar.gz` (x86_64, aarch64) | [Releases](https://github.com/Unanimous-Inc/infors/releases) |
| Windows | `.zip` / `.exe` (x86_64) | [Releases](https://github.com/Unanimous-Inc/infors/releases) |
| Any (Rust) | crates.io `infors` | [crates.io](https://crates.io/crates/infors) |
| Arch Linux | AUR | ⚠️ not published yet |
| macOS | Homebrew | ⚠️ not published yet |
| Windows | winget | ⚠️ not published yet |

## 📦 Installation


### Arch Linux: no AUR package yet

There is no AUR package today, so `yay -S infors` and `makepkg` against an `infors` PKGBUILD will
fail. Until one is published, use the prebuilt tarball below, `cargo install infors`, or build from
source. Arch is a first-class target in the platform table; only the packaging is missing.

### Homebrew and winget: not published yet

There is no Homebrew formula and no winget manifest either. macOS users build from source
(`cargo install infors`), and Windows users take the `.zip` below.



### Install on Debian / Ubuntu (via .deb)

Every release ships `.deb` packages for `x86_64` and `aarch64` on the [GitHub Releases](https://github.com/Unanimous-Inc/infors/releases) page:

```bash
sudo dpkg -i infors-<version>-debian-x86_64.deb
# ARM64: infors-<version>-debian-aarch64.deb
```

### Install on Fedora / RHEL (via .rpm)

The release also builds an `.rpm` package for `x86_64`:

```bash
sudo rpm -i infors-<version>-rhel-x86_64.rpm
# or
sudo dnf install infors-<version>-rhel-x86_64.rpm
```

### Install on other Linux distros (via tarball)

```bash
tar -xzf infors-<version>-linux-x86_64.tar.gz
./infors
# ARM64: infors-<version>-linux-aarch64.tar.gz
```

### Install on Windows (via .zip)

If you're on Windows, download the latest `.zip` (or the bare `.exe`) from the
[GitHub Releases](https://github.com/Unanimous-Inc/infors/releases), unpack it, and run `infors.exe`
from a terminal that can find it on `PATH`:

```powershell
Expand-Archive infors-<version>-windows-x86_64.zip -DestinationPath $env:USERPROFILE\bin
```

### Install from crates.io

Make sure you have [Rust & Cargo](https://rustup.rs/) installed:

```bash
cargo install infors
```

After that, just run:

```bash
infors
```

If you hit issues with `PATH`, try adding `~/.cargo/bin` to your shell:

```bash
export PATH="$HOME/.cargo/bin:$PATH"
```

---

### 🛠️ Manual Installation (Build from Source)

```bash
git clone https://github.com/Unanimous-Inc/infors.git
cd infors
cargo build --release
```

Add to PATH:

```bash
cp target/release/infors ~/.local/bin/
```

Then run:

```bash
infors
```

---

### Other ways to install

Besides the packaged releases, infors ships a Nix flake and a Dockerfile, and builds as a static musl binary.

#### Nix (flake)

The flake at the repository root builds the crate, pins nixpkgs by revision, and ships a dev shell with the toolchain plus the X11 libraries the resolution module links:

```bash
# run the latest commit without installing anything
nix run github:Unanimous-Inc/infors

# or install it into your profile
nix profile install github:Unanimous-Inc/infors

# work on it
git clone https://github.com/Unanimous-Inc/infors.git
cd infors
nix develop            # rustc, cargo, rustfmt, clippy, pkg-config, libX11, libXrandr
nix build .#default
./result/bin/infors --version
```

`nix build .#default` and `apps.default` both resolve to the same binary. The flake names nixpkgs by commit; run `nix flake lock` in your clone once if you would rather carry a `flake.lock`.

#### Docker

```bash
docker build -t infors .
docker run --rm infors              # the container's own system info
docker run --rm infors --version
docker run --rm infors --json
```

The image compiles on `rust:1.88-slim-bookworm` and runs on `debian:bookworm-slim` with only `libx11-6` and `libxrandr2` added, as the unprivileged `infors` user. Debian slim is the runtime base rather than distroless because infors shells out to optional helpers (`lspci`, `xrandr`, `xprop`, package managers): a distroless image has no shell to install or debug those, and no way to add them later without rebuilding. The container describes the container, so add `--pid=host --net=host` and mount `/etc/os-release` read-only if you want closer-to-host values.

#### Fully static binary

```bash
rustup target add x86_64-unknown-linux-musl
cargo build --release --target x86_64-unknown-linux-musl
```

The Linux resolution module links `libX11` and `libXrandr` directly, so the musl target needs musl builds of both. The straightforward route is a musl host or container:

```bash
docker run --rm -v "$PWD:/src" -w /src rust:alpine sh -c \
  'apk add --no-cache build-base libx11-dev libxrandr-dev && cargo build --release --target x86_64-unknown-linux-musl'
```

A `glibc` host without those musl libraries will fail at link time with `cannot find -lX11`, not at compile time.

---

## 📥 Using Piped Input

infors can accept piped input to use as the ASCII logo.

This allows you to create dynamic, fun logos on the fly using other command-line tools.

**Examples:**

```bash
echo "Rustacean" | infors
```

```bash
fortune | cowsay | infors
```

infors will detect piped input via `stdin` and render the ASCII art above your system information.

If no piped input is provided, it will fall back to your configured or auto-detected ASCII art.


---

## ⚙️ Configuration

On first run, infors writes a single `config.jsonc` file to your configuration directory:

```bash
# Linux
~/.config/infors/config.jsonc

# Windows
C:\Users\<username>\AppData\Roaming\infors\config.jsonc
```

The file uses JSON with comments (JSONC), so you can keep inline explanations next to your settings. It combines the previous trio of files into a single document with clear sections:

- `flags` — Display and formatting toggles.
- `modules` *(alias `layout`)* — Output order, headings, and custom rows.
- *(optional)* `logo` — Override ASCII art source or padding. Omitted keys fall back to defaults.

### flags section

The `flags` object fine-tunes how each block is rendered. Values shown below match the generated defaults; unset keys fall back to the same defaults internally.

| Key | Allowed values | Default | What it controls |
| --- | --- | --- | --- |
| `ascii_distro` | `"auto"` or distro name | `"auto"` | ASCII art selection. Piped input always overrides this. |
| `ascii_colors` | `"distro"` or comma list of color indices | `"distro"` | Palette for ASCII art and color swatches. |
| `custom_ascii_path` | `""` or path | `""` | Custom ASCII art file. Leave empty for bundled art. |
| `battery_display` | `"off"`, `"bar"`, `"infobar"`, `"barinfo"` | `"off"` | Battery meter style (or disable entirely). |
| `color_blocks` | string glyph | `"●"` | Character(s) used for the 16-color preview. |
| `cpu_brand` | `true` / `false` | `true` | Prefix CPU model with the vendor name. |
| `cpu_cores` | `true` / `false` | `true` | Show total core/thread counts. |
| `cpu_frequency` | `true` / `false` | `true` | Include advertised CPU frequency. |
| `cpu_speed` | `true` / `false` | `true` | Include current CPU speed reading. |
| `cpu_temp` | `"C"` / `"F"` | `"C"` | Temperature unit. Any other value skips conversion. |
| `cpu_show_temp` | `true` / `false` | `false` | Toggle CPU temperature output entirely. |
| `de_version` | `true` / `false` | `true` | Append desktop-environment version. |
| `distro_display` | `name`, `name_version`, `name_arch`, `name_model`, `name_model_version`, `name_model_arch`, `name_model_version_arch` | `"name"` | Level of OS detail shown in the distro line. |
| `disk_display` | `info`, `percentage`, `infobar`, `barinfo`, `bar` | `"info"` | Disk usage presentation for each mount. |
| `disk_subtitle` | `name`, `dir`, `none`, `mount` | `"dir"` | Label used alongside disk usage. |
| `disk_paths` | list of paths | `[]` | Mount points reported by the disk module. Empty means every real mount. |
| `memory_percent` | `true` / `false` | `true` | Add percentage to the memory line. |
| `memory_unit` | `kib`, `mib`, `gib` | `"mib"` | Preferred memory units. |
| `package_managers` | `off`, `on`, `tiny` | `"tiny"` | Package counter verbosity. |
| `refresh_rate` | `true` / `false` | `true` | Append monitor refresh rate where available. |
| `shell_path` | `true` / `false` | `false` | Print full shell path instead of name only. |
| `shell_version` | `true` / `false` | `true` | Append shell version. |
| `uptime_shorthand` | `full`, `tiny`, `seconds` | `"tiny"` | Uptime formatting style. |
| `os_age_shorthand` | `full`, `tiny`, `seconds` | `"tiny"` | OS install age formatting style. |

> ℹ️  Piped input (for example `fortune | cowsay | infors`) replaces the ASCII logo regardless of `ascii_distro` or `custom_ascii_path`.

Here is a compact example that shortens durations and hides temperature and refresh-rate extras:

```jsonc
{
  "flags": {
    "uptime_shorthand": "tiny",
    "cpu_show_temp": false,
    "refresh_rate": false,
    "package_managers": "on"
  }
}
```

### logo section (optional)

Use the `logo` object to point to custom ASCII art or adjust how the bundled ASCII art is padded. When `type` is `"file"` the `source` path behaves just like `custom_ascii_path`.

```jsonc
{
  "logo": {
    "type": "file",
    "source": "~/.config/infors/branding/about.txt",
    "padding": { "top": 2, "right": 6, "left": 0 }
  }
}
```

### modules array

The `modules` array (also accepted as `layout`) controls rendering order. Entries can be a literal string (`"break"` inserts an empty spacer) or an object describing a module. Objects accept a `type` (collector name such as `titles`, `distro`, `os_age`, `uptime`, etc.) and optional properties like `key` for the label or `format` for custom text.

```jsonc
{
  "modules": [
    "break",
    { "type": "custom", "format": "== System ==" },
    { "type": "titles", "key": "User" },
    { "type": "distro", "key": "Distro" },
    { "type": "cpu", "key": "CPU" },
    { "type": "memory", "key": "Memory" },
    { "type": "colors", "key": "" }
  ]
}
```

Rearrange, duplicate, or remove entries to customize your output. Insert `"break"` wherever you want an empty spacer line.

Besides the built-in collectors, these extra module types are available (run `infors --list-modules` for the full list):

`swap`, `icons`, `cursor`, `wm_theme`, `local_ip`, `terminal`, `locale`, `timezone`, `board`, `bios`, `boot_mode`, `virtualization`, `gpu_driver`, `battery_time`, `dark_mode`, `load`, `users`, `init`, `display_server`, `font`

---

### How to Edit

- Open `config.jsonc` in your favorite text editor.
- Read the inline comments for a full explanation of every option.
- Change values as you like, save, and re-run `infors` to see your changes.

For advanced details, see the comments in `config.jsonc` or check the [wiki](https://github.com/Unanimous-Inc/infors/wiki) (if available).

### Config workflow

The `infors config` family removes the guesswork from editing JSONC — where the file is, whether it parses, and what actually runs.

```bash
infors config path            # the active config path
infors config path --shell    # the same, as an `export XDG_CONFIG_HOME=...` line
infors config check           # parse it; errors report file:line:column, the key, and a hint
infors config init            # write the defaults if missing (--force to overwrite)
infors config show            # the effective config: defaults + file + any --flags
infors config schema          # the bundled JSON Schema, for editor tooling
infors config edit            # open it in $VISUAL / $EDITOR
```

`config check` points at the exact key instead of dumping a parser message:

```
❌ /home/you/.config/infors/config.jsonc:5:18
   key:   flags.cpu_brand
   error: expected bool
   hint:  write `true` or `false` without quotes
```

`config show` prints the merged result, so a screenshot setup is reproducible and reviewable — including flags from the command line:

```bash
infors config show --memory-unit gib --only cpu,memory
```

Unknown keys and unknown module names only warn, so existing configs keep working:

```
⚠️ Config: unknown key "memmory_unit" in flags (did you mean "memory_unit"?)
```

All entries are also listed under `infors config --help`, and every script from `infors --completions <shell>` completes them.

### CLI overrides

Need a temporary tweak for screenshots or testing? infors now mirrors most `flags` settings on the CLI so you can adjust the output without touching `config.jsonc`.

- `--config <path>` loads an alternate JSONC file. `--no-config` ignores files altogether and runs with the built-in defaults.
- `--json` prints the collected system information as JSON for scripts and status bars.
- `--no-color` (or `--plain`) disables ANSI colors; the `NO_COLOR` environment variable is honored too.
- `--modules cpu,memory,disk` composes a layout on the fly, `--list-modules` shows every valid name, and `--completions <shell>` prints completions for bash, zsh, fish, powershell, nushell or elvish.
- `--disk-path /,/home` limits the disk module to specific mount points.
- ASCII controls: `--ascii_distro <name>`, `--ascii_colors <list>`, `--custom_ascii_path <file>`, and `--color-blocks <glyph>`.
- Formatting knobs: `--battery-display`, `--disk-display`, `--disk-subtitle`, `--memory-unit`, `--packages`, `--uptime`, `--os-age`, `--distro-display`, `--cpu-temp-unit`.
- Layout helpers: `--only cpu,memory,shell` renders just the listed modules; `--hide gpu` removes modules from the current layout.
- Fun: `--donut` spins the ASCII logo as a 3D donut in your terminal (Ctrl+C to stop; a single frame is printed when output is piped).
- Boolean toggles come in pairs—use `--cpu-speed` / `--no-cpu-speed`, `--shell-path` / `--no-shell-path`, `--memory-percent` / `--no-memory-percent`, etc., for quick on/off control of individual fields.

Run `infors --help` to see the complete list of overrides.

## 💽 Caching

infors can cache the few collectors that are slow but rarely change, so repeat runs are faster:

| Collector  | Default TTL | Cached value                    |
| ---------- | ----------- | ------------------------------- |
| `packages` | 86400 s     | The final package summary        |
| `theme`    | 3600 s      | The desktop theme summary        |
| `wm`       | 3600 s      | The window manager name          |

Everything else is collected live on every run. Disk usage, memory, uptime, the now-playing song, battery state and CPU frequency are **never** cached.

The cache lives in `$XDG_CACHE_HOME/infors` (usually `~/.cache/infors`) on Linux and `%LOCALAPPDATA%\infors\cache` on Windows. Tune it in `config.jsonc`:

```jsonc
"cache": {
    "enabled": true,
    "ttl_seconds": { "packages": 86400, "theme": 3600, "wm": 3600 },
    "dir": "",
    "max_bytes": 1048576
}
```

- `--no-cache` disables the cache for one run.
- `--refresh` ignores existing entries and rewrites them.
- `--cache-dir <path>` uses a different directory.
- `--timing` prints a per-module table (module, milliseconds, cache hit) to stderr, so `infors --json --timing > info.json` keeps stdout clean.

Entries are versioned with a schema tag and the collector name. Corrupt, truncated or older-schema files are ignored and rewritten, writes use a temp file plus an atomic rename, and a failed write (read-only or full filesystem) is silently skipped. Cache keys include the flags that shaped the value (such as `package_managers`), so changing them never returns a stale entry, and `--json` output is byte-identical whether the cache is warm or cold.

`max_bytes` caps the whole directory (1 MiB by default). A write that would exceed it reclaims expired entries first, then evicts the oldest ones, so the cache can never grow without a bound; `infors cache stats` reports the running eviction count. Set it to `0` to stop the cache from writing anything.

### Managing the cache

| Command | What it does |
| ------- | ------------ |
| `infors cache stats` | Per collector: entries, bytes, oldest/newest age, TTL and state — `live`, `expired`, `corrupt`, `stale-schema` or `unknown` — then a one-line total. Corrupt, truncated and older-schema files are counted as reclaimable, never as live. |
| `infors cache prune` | Deletes everything that can never be served again (expired, corrupt, older schema, or a collector that is no longer cached) and reports the bytes reclaimed. Safe to run while `infors` is running. |
| `infors cache clear --all` | Deletes every entry. |
| `infors cache clear --collector packages` | Deletes one collector's entry; the flag repeats and accepts a comma-separated list. |

`cache clear` never guesses: with neither `--all` nor `--collector` it prints how much it would remove and exits non-zero, and `--yes` alone means "yes, everything". Nothing outside the cache directory is ever touched, and a cache directory that does not exist is reported as empty instead of as an error. The output is plain text with no color, so `infors cache stats | grep packages` works in scripts.

## 🎯 Roadmap

| Feature                     | Status        |
| --------------------------- | ------------- |
| Base module system          | ✅ Done       |
| Config file loader          | ✅ Done       |
| Custom layout tags          | ✅ Done       |
| GPU/CPU/Mem/DE/WM detection | ✅ Done       |
| Linux support               | ✅ Done       |
| Windows support             | ✅ Done       |
| Multi-Threading             | ✅ Done    |
| CLI override options        | ✅ Done       |
| ASCII art & theming         | 🔁 Basic      |
| Plugin/module system        | ❓ Maybe      |
| Fetch info over SSH         | ❓ Maybe      |

---

## 🤝 Contributing

1. Fork the repo
2. Create your branch (`git checkout -b feature/my-feature`)
3. Commit your changes (`git commit -m 'feat: add my feature'`)
4. Push to the branch (`git push origin feature/my-feature`)
5. Create a Pull Request

We welcome clean PRs and documented modules! ✨

Every PR runs the same gates as `main`. Run them locally before pushing:

```bash
cargo fmt --all -- --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked --all-targets     # unit + end-to-end CLI tests
RUSTDOCFLAGS="-D warnings" cargo doc --locked --no-deps --all-features
cargo deny --config cargo-deny.toml check
```

The test matrix covers Linux and Windows on stable plus the pinned MSRV
(`rust-version` in `Cargo.toml`, currently 1.88), `infors --json` is validated
against `schema.json`, and a coverage report is published as a build artifact.
`cargo deny` also runs weekly against the advisory database.

---

## 📄 License

[MIT](./LICENSE) License © [Unanimous-Inc](https://github.com/Unanimous-Inc)

---

## 💡 Inspiration

* [Neofetch](https://github.com/dylanaraps/neofetch)
* [Fastfetch](https://github.com/fastfetch-cli/fastfetch)
* [Rust](https://www.rust-lang.org/) — the foundation of infors
