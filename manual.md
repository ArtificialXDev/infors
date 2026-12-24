# infors Documentation

## Table of Contents
- [infors Documentation](#infors-documentation)
  - [Table of Contents](#table-of-contents)
  - [Overview](#overview)
  - [Quick Start](#quick-start)
  - [Features](#features)
  - [Supported platforms](#supported-platforms)
  - [Architecture](#architecture)
  - [Installation](#installation)
    - [From crates.io (Recommended)](#from-cratesio-recommended)
    - [Build from Source](#build-from-source)
    - [Binary Releases](#binary-releases)
    - [Other Ways to Install](#other-ways-to-install)
    - [Shell Completions](#shell-completions)
  - [Configuration](#configuration)
    - [Configuration Overview](#configuration-overview)
    - [flags section](#flags-section)
    - [logo section (optional)](#logo-section-optional)
    - [modules array](#modules-array)
    - [Caching](#caching)
    - [Cache Maintenance](#cache-maintenance)
    - [Reloading Configs](#reloading-configs)
    - [Config Workflow](#config-workflow)
  - [Information Blocks](#information-blocks)
    - [ASCII Art Block](#ascii-art-block)
    - [Titles](#titles)
    - [Operating System \& Distribution](#operating-system--distribution)
    - [Hardware Model](#hardware-model)
    - [OS Age](#os-age)
    - [Uptime](#uptime)
    - [Package Managers](#package-managers)
    - [Shell](#shell)
    - [Window Manager](#window-manager)
    - [Desktop Environment](#desktop-environment)
    - [Kernel](#kernel)
    - [CPU](#cpu)
    - [GPU](#gpu)
    - [Memory](#memory)
    - [Disk Usage](#disk-usage)
    - [Resolution](#resolution)
    - [Theme](#theme)
    - [Battery](#battery)
    - [Now Playing](#now-playing)
    - [Terminal Color Swatch](#terminal-color-swatch)
  - [ASCII Art \& Colors](#ascii-art--colors)
  - [Usage](#usage)
    - [Interactive Examples](#interactive-examples)
    - [Command-Line Options](#command-line-options)
    - [Exit Codes](#exit-codes)
  - [Customization](#customization)
    - [Profiles \& Version Control](#profiles--version-control)
    - [Themes](#themes)
    - [Theming Recipes](#theming-recipes)
  - [Scripting \& Automation](#scripting--automation)
  - [Performance \& Diagnostics](#performance--diagnostics)
  - [Troubleshooting](#troubleshooting)
  - [Frequently Asked Questions](#frequently-asked-questions)
  - [Contributing](#contributing)
  - [Support](#support)
  - [License](#license)
  - [Inspiration](#inspiration)
  - [Appendix](#appendix)
    - [Default Modules Example](#default-modules-example)
    - [Color Index Reference](#color-index-reference)
    - [Glossary](#glossary)

---

## Overview

**infors** is a fast, minimal, and highly customizable system information tool written in Rust. It is designed as a modern alternative to Neofetch, providing beautiful, colorized terminal output and deep configuration for power users. Every element that infors prints can be reordered and restyled without touching the source code. Users who love to tinker get full control, while sane defaults make the first run delightful.

---

## Quick Start

1. Install infors via `cargo install infors`.
2. Run `infors` to generate the default configuration file.
3. Open `config.jsonc` in `~/.config/infors/` (Linux) or `C:\Users\<you>\AppData\Roaming\infors\` (Windows).
4. Edit the `flags` or `modules` sections, then re-run `infors` to see your changes instantly.

---

## Features
- Blazing fast startup thanks to Rust and minimal I/O.
- Modular design: enable or disable any information block independently.
- Fully customizable output layout, labels, and color palette.
- Rich ASCII art support with distro detection and custom artwork.
- Tracks packages, shell, GPU, DE/WM, theme, and more per platform.
- Commented configuration file shipped in human-readable JSONC format.
- Works on Linux, Windows, macOS and FreeBSD with feature-aware fallbacks (see [Supported platforms](#supported-platforms)). Windows binaries are not released; install the Linux build inside WSL or build from source.
- Plays nicely in scripts, status bars, and login shells.


---

## Supported platforms
| Platform | Modules | Verified |
| --- | --- | --- |
| Linux | Full set, including distro detection, WM/DE, theme, resolution, battery and package managers | CI (`ubuntu-latest`) |
| Windows | Full set from the registry and DXGI; no Windows binary is released, so install the Linux build inside WSL or build from source | CI (`windows-latest`) |
| macOS 11+ | Full set: distro and codename, model identifier, CPU, memory, disks, GPUs, `pmset` battery, Homebrew and MacPorts | CI (`macos-latest`) |
| FreeBSD | Full set: OS/kernel, SMBIOS model, CPU, memory, disks, `pciconf` GPUs, ACPI battery, `pkg` | Native backend in the tree; not built or tested in CI (GitHub hosts no FreeBSD runner) |
| WSL | Linux build; the `wsl` extra module names the Windows build | Linux CI leg |

Collectors return nothing instead of failing when a value is unavailable, so a module that does not exist on a platform shows `Unknown` or is simply blank. External commands used by the macOS and FreeBSD backends are always bounded by a timeout.

Notes: macOS and FreeBSD do not report CPU temperature without root; Apple Silicon does not expose a CPU clock; the macOS model line is the model identifier (`MacBookPro18,3`).

---

## Architecture

infors separates data gathering from rendering:
- **Collectors** probe the system for raw information (CPU, GPU, packages, etc.).
- **Flags** control how the collected data is transformed or formatted.
- **Layout** orders and labels the final output, stitching in ASCII art and colors.

Collectors rely on platform-specific backends where necessary. When a value cannot be fetched on the current platform, infors falls back to safe defaults or hides the block entirely if configured to do so. This design keeps runtime fast and makes new modules easy to add.

---

## Installation

### From crates.io (Recommended)

Make sure you have [Rust & Cargo](https://rustup.rs/) installed:

```bash
cargo install infors
```

Then run:

```bash
infors
```

If you have issues with `PATH`, add Cargo's bin directory:

```bash
export PATH="$HOME/.cargo/bin:$PATH"
```

### Build from Source

```bash
git clone https://github.com/Unanimous-Inc/infors.git
cd infors
cargo build --release
```

Add to PATH:

```bash
cp target/release/infors ~/.local/bin/
```

### Binary Releases

Prebuilt Linux archives (`.deb`, `.rpm`, tarball) are published on the releases page. No Windows binary is released: on Windows, install the Linux build inside [WSL](https://learn.microsoft.com/windows/wsl/) or build from source.

1. Download the archive for your architecture.
2. Extract the binary into a directory that is in your `PATH`.
3. Optionally rename the binary to `infors` for consistency.

### Other Ways to Install

infors also ships a Nix flake (`nix run github:Unanimous-Inc/infors`), a Dockerfile, and a recipe for a fully static `x86_64-unknown-linux-musl` build. The commands live in one place — [Other ways to install](README.md#other-ways-to-install) in the README — and this manual does not duplicate them.

### Shell Completions

`infors --completions <SHELL>` prints a completion script for `bash`, `zsh`, `fish`, `powershell`, `nushell` and `elvish`. Each script covers every flag, both halves of every boolean toggle and the six `config` actions, and completes module names for `--modules`, `--only` and `--hide`, theme names for `--theme` and the six supported shells for `--completions`. The flag list is generated from the same table as `infors --help`, so the two cannot drift apart.

| Shell | Install |
| --- | --- |
| bash | `infors --completions bash > ~/.local/share/bash-completion/completions/infors` |
| zsh | `infors --completions zsh > "${fpath[1]}/_infors"` |
| fish | `infors --completions fish > ~/.config/fish/completions/infors.fish` |
| powershell | add `infors --completions powershell \| Out-String \| Invoke-Expression` to `$PROFILE` |
| nushell | `infors --completions nushell \| save -f ~/.config/nushell/completions/infors.nu`, then `source` that file from `config.nu` |
| elvish | `infors --completions elvish >> ~/.config/elvish/rc.elv` |

Re-run the matching command after upgrading infors so new flags show up. You can still shorten the command with aliases:
- Add `alias lf='infors'` to your shell rc file.
- Combine with other tools, for example `alias lff='infors --list-options | fzf'`.

---

## Configuration

infors stores its settings in a single JSON-with-comments file so you get structured data and helpful inline guidance.

- **Linux:** `~/.config/infors/config.jsonc`
- **Windows:** `C:\Users\<username>\AppData\Roaming\infors\config.jsonc`

### Configuration Overview

| Section | Purpose | Typical Changes |
| ------- | ------- | ---------------- |
| `flags` | Formatting, measurement units, ASCII art preferences | Switch palettes, change CPU display detail, adjust disk layout |
| `modules` (`layout`) | Ordering, separators, and custom rows | Reorder modules, add headings, insert breaks |
| `logo` (optional) | ASCII art source and padding overrides | Point to a custom file, add spacing, nudge the logo

The file is authored in JSONC, which is JSON plus `//` comments. Every default entry includes a brief explanation right in the file.

### flags section

The `flags` object tunes how each block of information is displayed. Each key has a descriptive comment explaining valid values. Highlights include:

- **ascii_distro**: `"auto"` detects the current distro or accepts a specific name (e.g., `"arch"`, `"ubuntu"`).
- **ascii_colors**: Use `"distro"` for defaults or provide a comma-separated list such as `"1,2,4,5"`.
- **custom_ascii_path**: Absolute or relative path to custom ASCII art. Leave empty for built-ins.
- **battery_display**: Choose `off`, `bar`, `infobar`, or `barinfo` to control battery appearance.
- **color_blocks**: Characters used for the color bar (e.g., `███` or `###`).
- **cpu_brand / cpu_cores / cpu_frequency / cpu_speed**: Boolean flags to display respective CPU details.
- **cpu_temp**: Choose `"C"` or `"F"` for temperature units.
- **cpu_show_temp**: Toggle temperature visibility without losing other CPU info.
- **de_version**: Show or hide desktop environment version numbers.
- **distro_display**: Granularity of OS info. Options include `name`, `name_version`, `name_arch`, `name_model`, `name_model_version`, `name_model_arch`, `name_model_version_arch`.
- **disk_display**: Render disks as `info`, `percentage`, `infobar`, `barinfo`, or `bar`.
- **disk_subtitle**: Subtitle strategy per disk (`name`, `dir`, `none`, `mount`).
- **memory_percent**: Show memory as a percentage alongside absolute values.
- **memory_unit**: Select `kib`, `mib`, or `gib` to standardize units.
- **package_managers**: Display `off`, `on`, or `tiny` counts depending on how much detail you want.
- **refresh_rate**: Enable detection of display refresh rates (supported on select setups).
- **shell_path** / **shell_version**: Control whether infors prints the full shell path or version.
- **uptime_shorthand**: Choose `full`, `tiny`, or `seconds` based on your preferred format.
- **os_age_shorthand**: Match `uptime_shorthand` but for the dedicated OS install age module.

Most options are purely visual. If a certain value is unsupported on your system, infors gracefully falls back to the closest available presentation.
Piped input (for example `fortune | cowsay | infors`) always overrides `ascii_distro` and `custom_ascii_path`.

**Quick reference for `flags`:**

| Key | Allowed values | Default | Notes |
| --- | --- | --- | --- |
| `ascii_distro` | `"auto"` or distro name | `"auto"` | Select bundled ASCII art; piped input overrides it. |
| `ascii_colors` | `"distro"` or comma list of color IDs | `"distro"` | Palette for ASCII art and color swatches. |
| `custom_ascii_path` | `""` or file path | `""` | Use your own ASCII art from disk. |
| `battery_display` | `"off"`, `"bar"`, `"infobar"`, `"barinfo"` | `"off"` | Battery appearance (or hide completely). |
| `color_blocks` | Any string glyph | `"●"` | Characters drawn in the color swatch. |
| `cpu_brand` | `true` / `false` | `true` | Include CPU vendor prefix. |
| `cpu_cores` | `true` / `false` | `true` | Show logical/physical core counts. |
| `cpu_frequency` | `true` / `false` | `true` | Print advertised CPU frequency. |
| `cpu_speed` | `true` / `false` | `true` | Print current CPU speed reading. |
| `cpu_temp` | `"C"` / `"F"` | `"C"` | Temperature unit; any other value disables conversion. |
| `cpu_show_temp` | `true` / `false` | `false` | Toggle temperature column without touching other CPU data. |
| `de_version` | `true` / `false` | `true` | Append the desktop-environment version where possible. |
| `distro_display` | `name`, `name_version`, `name_arch`, `name_model`, `name_model_version`, `name_model_arch`, `name_model_version_arch` | `"name"` | Level of OS detail shown. |
| `disk_display` | `info`, `percentage`, `infobar`, `barinfo`, `bar` | `"info"` | Disk usage layout. |
| `disk_subtitle` | `name`, `dir`, `none`, `mount` | `"dir"` | Per-disk subtitle label. |
| `memory_percent` | `true` / `false` | `true` | Add percentage to the memory row. |
| `memory_unit` | `kib`, `mib`, `gib` | `"mib"` | Preferred unit for memory. |
| `package_managers` | `off`, `on`, `tiny` | `"tiny"` | Package counter verbosity. |
| `refresh_rate` | `true` / `false` | `true` | Append display refresh rate. |
| `shell_path` | `true` / `false` | `false` | Show full shell path versus just the binary name. |
| `shell_version` | `true` / `false` | `true` | Append shell version. |
| `uptime_shorthand` | `full`, `tiny`, `seconds` | `"tiny"` | Session uptime format. |
| `os_age_shorthand` | `full`, `tiny`, `seconds` | `"tiny"` | Installation age format. |

Every key above can be overridden from the CLI for quick experiments—for example `infors --battery-display barinfo` or `infors --no-shell-version`. See [Command-Line Options](#command-line-options) for the full list.

```jsonc
{
  "flags": {
    "ascii_distro": "auto",
    "battery_display": "barinfo",
    "shell_version": true
  }
}
```

### logo section (optional)

The `logo` object controls ASCII art. Use it to point to a file (`source`), specify how infors should select art (`type`), or adjust spacing (`padding`). Leave the section out entirely to keep automatic behavior.

```jsonc
{
  "logo": {
    "type": "file",
    "source": "~/.config/infors/branding/about.txt",
    "padding": { "top": 2, "right": 6, "left": 0 }
  }
}
```

Use `type: "auto"` to keep built-in detection. `padding.top`, `.right`, and `.left` accept integers, letting you add leading blank lines, widen the gap between art and text, or nudge the art horizontally.

### modules array

The `modules` array (also accepted as `layout`) governs ordering, headings, and custom rows. Entries can be literal strings (use `"break"` for a blank spacer line) or objects describing a module.

```jsonc
{
  "modules": [
    "break",
    { "type": "custom", "format": "== System ==" },
    { "type": "titles", "key": "User" },
    { "type": "distro", "key": "Distro" },
    { "type": "cpu", "key": "CPU" },
    { "type": "colors", "key": "" }
  ]
}
```

- **type**: Matches the collectors listed below under [Information Blocks](#information-blocks).
- **key**: Optional label printed before the value. Leave empty (`""`) for no label.
- **format**: When `type` is `custom`, print the supplied string as-is.
- Duplicate entries are allowed if you want to emphasize a field in multiple places.
- Remove entries to hide a block entirely, or insert `"break"` for spacing.

### Caching

The `cache` section stores the slowest collectors on disk between runs. It is an optimization only: a missing, expired, unreadable or corrupt entry always falls back to collecting the value live.

```jsonc
"cache": {
    "enabled": true,
    "ttl_seconds": { "packages": 86400, "theme": 3600, "wm": 3600, "wsl": 86400 },
    "dir": "",
    "max_bytes": 1048576
}
```

- **enabled**: Master switch (default `true`). `--no-cache` disables it for a single run.
- **ttl_seconds**: Per-collector lifetime in seconds. Only `packages`, `theme`, `wm` and the `wsl` module can be cached; setting a collector to `0` keeps it live.
- **dir**: Cache directory override. Empty uses `$XDG_CACHE_HOME/infors` (`~/.cache/infors`) on Linux and `%LOCALAPPDATA%\infors\cache` on Windows.
- **max_bytes**: Size cap for the whole directory, in bytes (default `1048576`, 1 MiB). A write that would exceed it reclaims expired entries first and then evicts the oldest ones; `0` stops the cache from writing anything.

Dynamic values — disk usage, memory, uptime, now playing, battery state and CPU frequency — are never cached. Entries carry a schema tag and the collector name, writes are atomic (temp file plus rename), and a failed write is ignored, so a read-only or full filesystem simply runs without the cache. `--refresh` ignores existing entries and rewrites them.

### Cache Maintenance

`infors cache` answers what is on disk, how big it is, and how to reclaim it. Every entry is an optimization, so deleting one costs nothing but a live collection on the next run, and nothing outside the resolved cache directory is ever touched.

| Command | What it does |
| ------- | ------------ |
| `infors cache stats` | Per collector: entries, bytes, oldest/newest age, TTL and state, then a one-line total. |
| `infors cache prune` | Deletes expired, corrupt, older-schema and no-longer-cached entries, then reports the bytes reclaimed. |
| `infors cache clear --all` | Deletes every entry. |
| `infors cache clear --collector <name>` | Deletes one collector's entry; repeatable and comma-separated. |

The state column of `cache stats` is one of:

- **live**: within its TTL, so the next run serves it.
- **expired**: past its TTL, or its collector is configured with a TTL of `0`.
- **corrupt**: unreadable, truncated, or tagged as a different collector; ignored and rewritten by the next run.
- **stale-schema**: written by another version's schema tag; likewise ignored and rewritten.
- **unknown**: belongs to a collector that is never cached, so it is never read.

Corrupt, truncated, stale-schema and unknown files are counted in the total as reclaimable, never as live. `cache stats` also prints the configured `limit`, whether the cache is `enabled`, and how many live entries the size cap has evicted so far.

`cache clear` refuses to guess: with neither `--all` nor `--collector` it prints how much it would remove and exits non-zero, and `--yes` on its own means "yes, everything". A missing cache directory is reported as empty rather than as an error. Both `clear` and `prune` are safe to run while another `infors` is running: a file that disappears first counts as reclaimed, and a failed delete is reported on stderr and makes the command exit `1`.

### Reloading Configs

infors reads configuration at startup. When you update `config.jsonc`:
1. Save your changes.
2. Re-run `infors` to apply them.
3. If the output looks wrong, run `infors config check` — it reports the exact line, column, key, and a hint for the problem.

### Config Workflow

`infors config` groups the everyday config chores into subcommands. They read the same file the renderer reads, including `--config <path>` and `--no-config`, so what you inspect is what runs.

| Command | What it does |
| ------- | ------------ |
| `infors config path` | Print the active config path. `--shell` prints an `export XDG_CONFIG_HOME=...` line instead, for scripts. |
| `infors config init` | Write the bundled default config if missing; `--force` overwrites an existing file. |
| `infors config check` | Parse the active config. Prints `config.jsonc:line:column`, the offending key, and a hint on failure. |
| `infors config edit` | Open the config in `$VISUAL`, then `$EDITOR`; errors clearly when neither is set. |
| `infors config show` | Print the effective configuration — defaults, then the file, then any flags given on the command line — as JSONC. |
| `infors config schema` | Print the bundled JSON Schema, for editors that can take a schema from stdout. |

```bash
$ infors config check
✔️ Config OK: /home/you/.config/infors/config.jsonc (24 flags keys, 24 modules)

$ infors config check   # after a typo
❌ /home/you/.config/infors/config.jsonc:5:18
   key:   flags.cpu_brand
   error: expected bool
   hint:  write `true` or `false` without quotes

$ infors config show --memory-unit gib --only cpu,memory
// Effective infors configuration: defaults <- /home/you/.config/infors/config.jsonc <- CLI flags
{ ... }
```

Validation is deliberately forgiving: unknown keys and unknown module names are reported as warnings with a "did you mean" suggestion, and the run continues with the keys it does understand:

```
⚠️ Config: unknown key "memmory_unit" in flags (did you mean "memory_unit"?)
⚠️ Config: unknown module "cupp" in modules[1] (did you mean "cpu"?)
```

`config check` exits `0` when the file parses (warnings included) and `1` when it does not. `infors config --help` lists every subcommand, and every script from `--completions <shell>` completes them.

---

## Information Blocks

Each entry in the `modules` array triggers a collector. The summaries below highlight the module name, which flags influence it, and any notable behavior so you can tailor layouts quickly.

### ASCII Art Block
- **Module entry**: Implicit (renders alongside the `titles` module)
- **Flags**: `ascii_distro`, `ascii_colors`, `custom_ascii_path`
- **Data**: Distro-specific or custom ASCII artwork.
- **Notes**: Pair with `titles` for the classic banner look, or pipe input to override art on the fly.

### Titles
- **Module entry**: `titles`
- **Flags**: Inherits ASCII palette; no dedicated flags.
- **Data**: Current user and hostname.
- **Notes**: Commonly the first info row, aligning the banner with text output.

### Operating System & Distribution
- **Module entry**: `distro`
- **Flags**: `distro_display`
- **Data**: Distro name, version, architecture, and optionally hardware model depending on `distro_display`.
- **Notes**: Windows reports edition and build when available.

### Hardware Model
- **Module entry**: `model`
- **Flags**: None directly; `distro_display` can embed the same info in the distro row.
- **Data**: Motherboard, laptop chassis, or device identifier.
- **Notes**: Useful for multi-device screenshots or inventory output.

### OS Age
- **Module entry**: `os_age`
- **Flags**: `os_age_shorthand`
- **Data**: Time since the current OS install or root filesystem creation.
- **Notes**: Combine with `uptime` to show both install age and current session length.

### Uptime
- **Module entry**: `uptime`
- **Flags**: `uptime_shorthand`
- **Data**: Time since the last boot using the best available system clock.
- **Notes**: `tiny` formatting condenses the value for compact layouts.

### Package Managers
- **Module entry**: `packages`
- **Flags**: `package_managers`
- **Data**: Package counts aggregated from supported managers on your platform. Unsupported managers are skipped silently.
- **Notes**: `tiny` mode displays a short summary such as `pacman(1200)`.

### Shell
- **Module entry**: `shell`
- **Flags**: `shell_path`, `shell_version`
- **Data**: Active shell process. On Windows, respects PowerShell, cmd, and third-party shells.
- **Notes**: Disable both flags for the cleanest single-word shell output.

### Window Manager
- **Module entry**: `wm`
- **Flags**: None in the `flags` section.
- **Data**: Currently running window manager, including Wayland compositors where detected.
- **Notes**: Requires a graphical session; falls back gracefully otherwise.

### Desktop Environment
- **Module entry**: `de`
- **Flags**: `de_version`
- **Data**: Desktop environment name and optional version.
- **Notes**: Set `de_version=false` to avoid noise when the version cannot be detected.

### Kernel
- **Module entry**: `kernel`
- **Flags**: None in the `flags` section.
- **Data**: Kernel or OS build string.
- **Notes**: On Windows, shows the NT kernel version.

### CPU
- **Module entry**: `cpu`
- **Flags**: `cpu_brand`, `cpu_cores`, `cpu_frequency`, `cpu_speed`, `cpu_temp`, `cpu_show_temp`
- **Data**: CPU vendor, model, clock speeds, core counts, and optional temperature.
- **Notes**: Temperature collection depends on platform sensors; disable `cpu_show_temp` if sensors are unreliable.

### GPU
- **Module entry**: `gpu`
- **Flags**: None in the `flags` section.
- **Data**: Active graphics adapter(s).
- **Notes**: Multi-GPU systems are collapsed or listed individually depending on platform.

### Memory
- **Module entry**: `memory`
- **Flags**: `memory_percent`, `memory_unit`
- **Data**: RAM usage, optionally with percentage.
- **Notes**: `memory_unit` enforces consistent units across outputs.

### Disk Usage
- **Module entry**: `disk`
- **Flags**: `disk_display`, `disk_subtitle`, `disk_paths`
- **Data**: Mounted filesystem usage, one row per real mount (pseudo, container and network filesystems are skipped).
- **Notes**: `infobar` and `barinfo` draw textual bars for a quick overview. Set `disk_paths` (or `--disk-path`) to report specific mount points.

### Resolution
- **Module entry**: `resolution`
- **Flags**: `refresh_rate`
- **Data**: Connected monitor resolutions, optionally including refresh rate when supported.
- **Notes**: Ideal for showcasing multi-monitor setups.

### Theme
- **Module entry**: `theme`
- **Flags**: None in the `flags` section.
- **Data**: GTK/Qt theme names when available.
- **Notes**: Falls back silently if the theme cannot be detected.

### Battery
- **Module entry**: `battery`
- **Flags**: `battery_display`
- **Data**: Battery charge, status, and optionally bars.
- **Notes**: Desktop users can remove the module entirely to avoid empty placeholders.

### Now Playing
- **Module entry**: `song`
- **Flags**: None in the `flags` section.
- **Data**: Integrates with common media players via MPRIS or platform APIs.
- **Notes**: Appears only when playback is active and a song title is available.

### Terminal Color Swatch
- **Module entry**: `colors`
- **Flags**: `color_blocks`, `ascii_colors`
- **Data**: Color palette preview showing up to 16 colors.
- **Notes**: Customize `color_blocks` to change the glyph used in the swatch.

### Extra Modules
These lightweight collectors can be inserted anywhere in the layout (see `infors --list-modules`):

| Module | Data |
| ------ | ---- |
| `swap` | Used/total swap |
| `icons` | Icon theme |
| `cursor` | Cursor theme |
| `wm_theme` | Window manager theme |
| `local_ip` | Primary local IPv4 address |
| `terminal` | Terminal emulator and version |
| `locale` | Message locale |
| `timezone` | System timezone |
| `board` | Motherboard vendor/model |
| `bios` | Firmware version and date |
| `boot_mode` | UEFI or legacy BIOS |
| `virtualization` | VM/container detection |
| `gpu_driver` | GPU kernel driver and VRAM |
| `battery_time` | Estimated battery time remaining |
| `dark_mode` | Light/dark color scheme |
| `load` | 1/5/15 minute load average |
| `users` | Logged-in users |
| `init` | Init system |
| `display_server` | Wayland, X11 or Windows |
| `font` | UI font |
| `wsl` | Windows build behind WSL, e.g. `Windows 11 build 22631 (WSL 2)` |

Missing values render as `Unknown`; remove the row from the layout if a module is not useful on your platform.

---

## ASCII Art & Colors

ASCII art is central to infors's personality. You can:
- Set `ascii_distro` to `auto` for automatic distro detection.
- Pick any built-in art by name (e.g., `"arch"`, `"ubuntu"`, `"fedora"`, `"windows"`).
- Supply a custom art file via `custom_ascii_path`, or via the `logo` block (`type: "file"`, `source`).
- Adjust spacing with `logo.padding` (`top`, `right`, `left`).
- Override palette with `ascii_colors`. Use terminal color indexes (`0`-`7` for standard, `8`-`15` for bright).

Tips:
- Keep custom art within 30-40 characters wide for the best fit.
- Mix and match ASCII art with a minimalist data layout for wallpapers or screenshots.
- Pair ASCII palettes with the `color_blocks` glyph to maintain a unified look.

---

## Usage

Run infors directly from the terminal. It reads configs, gathers data, and prints the decorated output in one pass.

### Interactive Examples

```bash
# Show default output
infors

# Dump all available configuration keys (with inline docs)
infors --list-options

# Pipe into a file for sharing
infors > infors.txt
```

Combine with other tools:

- `watch -n 5 infors` monitors uptime or battery over time.
- `tmux display-message "$(infors | head -n 12)"` shows a compact summary inside tmux.
- `infors` can be run inside login scripts to greet you with fresh system info.

### Command-Line Options

- **Core utilities**
  - `infors -h | --help` — Show usage information.
  - `infors -V | --version` — Print version and exit.
  - `infors -i | --init` — Generate default configs in `~/.config/infors/`.
  - `infors -r | --reinit` — Recreate configs from bundled defaults.
  - `infors --config <path>` — Load configuration from a custom JSONC file.
  - `infors --no-config` — Ignore files and boot with compiled-in defaults.
  - `infors --list-options` — Print every config key with a short description.
  - `infors --list-modules` — List every module name usable in the layout.
  - `infors --json` — Print collected values as JSON and exit.
  - `infors --timing` — Print per-module wall time (and cache hits) to stderr.
  - `infors --no-cache` — Disable the on-disk cache for this run.
  - `infors --refresh` — Ignore cached values and rewrite them.
  - `infors --cache-dir <path>` — Use a custom cache directory.
  - `infors --completions <shell>` — Print completions for bash, zsh, fish, powershell, nushell or elvish.
  - `infors cache stats` — Show entries, bytes, age, TTL and state per collector.
  - `infors cache prune` — Reclaim expired, corrupt and older-schema entries.
  - `infors cache clear --all | --collector <name>` — Delete cached entries.
  - `infors --no-color | --plain` — Disable ANSI colors (also honors `NO_COLOR`).

- **ASCII & formatting overrides**

  | Option | Example | Effect |
  | ------ | ------- | ------ |
  | `--ascii_distro <name>` | `--ascii_distro arch_small` | Force a specific ASCII logo. |
  | `--ascii_colors <list>` | `--ascii_colors 1,5,2,4` | Override palette with comma-separated color indices. |
  | `--custom_ascii_path <file>` | `--custom_ascii_path ~/.config/art.txt` | Load ASCII art from disk. |
  | `--color-blocks <glyph>` | `--color-blocks ███` | Change the glyph used for the color swatch. |
  | `--battery-display <mode>` | `--battery-display barinfo` | Swap between `off`, `bar`, `infobar`, and `barinfo`. |
  | `--disk-display <mode>` | `--disk-display percentage` | Choose disk representation (`info`, `percentage`, `infobar`, `barinfo`, `bar`). |
  | `--disk-subtitle <mode>` | `--disk-subtitle mount` | Pick disk labels (`name`, `dir`, `none`, `mount`). |
  | `--memory-unit <unit>` | `--memory-unit gib` | Standardize memory units (`kib`, `mib`, `gib`). |
  | `--packages <mode>` | `--packages tiny` | Control package summaries (`off`, `on`, `tiny`). |
  | `--uptime <mode>` | `--uptime seconds` | Set uptime shorthand (`full`, `tiny`, `seconds`). |
  | `--os-age <mode>` | `--os-age full` | Set OS age shorthand (same accepted values as uptime). |
  | `--distro-display <mode>` | `--distro-display name_model_arch` | Adjust distro detail level. |
  | `--cpu-temp-unit <unit>` | `--cpu-temp-unit off` | Choose `C`, `F`, or disable CPU temperature output. |
  | `--theme <name>` | `--theme nord` | Use a bundled or user color theme for this run. |
  | `--list-themes` | `--list-themes` | Preview every theme with its source and a swatch line. |
  | `--no-theme` | `--no-theme` | Ignore config/CLI themes and use the built-in default. |

- **Boolean toggles**

  Every toggle is available as a pair. Examples:
  - `--memory-percent` / `--no-memory-percent`
  - `--cpu-show-temp` / `--no-cpu-show-temp`
  - `--cpu-speed` / `--no-cpu-speed`
  - `--cpu-frequency` / `--no-cpu-frequency`
  - `--cpu-cores` / `--no-cpu-cores`
  - `--cpu-brand` / `--no-cpu-brand`
  - `--shell-path` / `--no-shell-path`
  - `--shell-version` / `--no-shell-version`
  - `--refresh-rate` / `--no-refresh-rate`
  - `--de-version` / `--no-de-version`

- **Layout helpers**
  - `--only cpu,memory,shell` — Render only the listed modules (order comes from the config).
  - `--hide gpu,colors` — Remove specific modules from the current layout.
  - `--modules cpu,memory,disk` — Build the layout from scratch using the listed modules.
  - `--disk-path /,/home` — Limit the disk module to specific mount points.

- **Config subcommands**
  - `infors config path [--shell]` — Print the active config path (or an `export XDG_CONFIG_HOME=...` line).
  - `infors config init [--force]` — Write the default config if missing; `--force` overwrites it.
  - `infors config check` — Validate the config and report errors as `file:line:column` with the key and a hint.
  - `infors config edit` — Open the config in `$VISUAL`/`$EDITOR`.
  - `infors config show` — Print the effective merged config (defaults + file + `--flags`) as JSONC.
  - `infors config schema` — Print the bundled JSON Schema.

- **Easter eggs**
  - `--donut` — Spin the ASCII logo as a 3D donut in the terminal. Press Ctrl+C to exit; when output is piped, a single frame is printed. Piped ASCII input is used as the donut texture, e.g. `fortune | cowsay | infors --donut`.

Use these overrides for quick tests; persistent changes still live in `config.jsonc`.

### Exit Codes

- `0` — Execution succeeded, output was printed.
- `1` — General failure (configuration parsing, IO error, unsupported platform call).

---

## Customization

infors thrives on personalization. Since configs are regular text files, you can use your favorite editor, track changes in version control, and share profiles with friends.

### Profiles & Version Control

- Store multiple config sets under version control, e.g., `~/.config/infors/profiles/`.
- Symlink or copy the desired `config.jsonc` before running infors.
- For remote machines, keep configs in a dotfiles repository and bootstrap them with shell scripts.

### Themes

infors bundles nine named palettes that recolor labels, values, separators, and the ASCII logo as
one unit. Themes are self-contained: each one defines a title, label, value, accent, key,
separator, error and warn color, plus eight slots for the logo.

- `default` — terminal colors from the distro palette; identical to releases before themes.
- `catppuccin-mocha`, `catppuccin-latte`
- `gruvbox-dark`, `nord`, `tokyo-night`, `dracula`, `solarized-dark`, `monochrome`

Preview them with `infors --list-themes`, which prints one swatch line per theme in that theme's
own colors. Apply one for a single run with `--theme <name>`, or persistently with the top-level
`theme` key:

```jsonc
{
    "theme": "catppuccin-mocha"
}
```

Resolution order, highest first: `--no-theme`, `--theme`, the config `theme` key, then `default`.
Unknown names on the command line exit with status `1` and a list of valid names (plus a
"did you mean" hint when the spelling is close); an unknown value in the config only warns and
falls back to `default`.

#### User themes

Any `*.jsonc` file in the themes directory joins the palette list, so custom themes work exactly
like bundled ones:

| Platform | Themes directory |
| --- | --- |
| Linux / BSD | `$XDG_CONFIG_HOME/infors/themes` (usually `~/.config/infors/themes`) |
| Windows | `%APPDATA%\infors\themes` |

`INFORS_THEMES_DIR` replaces that directory for tools and scripts that keep themes elsewhere.

A file holds one palette with the same structure as the bundled themes: an optional `name`
(defaults to the file name without `.jsonc`), an optional `description`, and a `palette` object
with the eight role colors plus eight `ascii` slots. Colors are raw ANSI escapes; JSONC accepts
`\x1b` for ESC. `assets/example-theme.jsonc` ships a commented, complete example.

```jsonc
{
    "name": "nord-ish",
    "description": "Nord-derived blues",
    "palette": {
        "title": "\x1b[1;38;5;110m",
        "label": "\x1b[38;5;109m",
        "value": "\x1b[0;38;5;254m",
        "accent": "\x1b[38;5;139m",
        "key": "\x1b[38;5;109m",
        "separator": "\x1b[38;5;240m",
        "error": "\x1b[38;5;131m",
        "warn": "\x1b[38;5;186m",
        "ascii": ["\x1b[38;5;109m", "\x1b[38;5;110m", "\x1b[38;5;144m", "\x1b[38;5;186m",
                  "\x1b[38;5;139m", "\x1b[38;5;131m", "\x1b[38;5;254m", "\x1b[38;5;240m"]
    }
}
```

- **Precedence.** A user file shadows a bundled theme with the same name: `nord.jsonc` replaces
  `nord` for `--theme nord`, the config key, and `--list-themes`. `--no-theme` always returns the
  built-in `default`.
- **Partial palettes.** Any omitted color falls back to the default palette. The run still
  renders and prints one warning on stderr naming the missing fields (`palette.value`,
  `palette.ascii`, ...).
- **Broken files.** A file that is not UTF-8, is not valid JSONC, or has a wrong-typed field is
  reported with the file name, the field, and the expected type, then skipped:

  ```
  ⚠️ Theme file "oops.jsonc": field "palette.title": expected a string, found a number (skipped; "oops" falls back to "default")
  ```

  Requesting that theme falls back to `default` with a warning instead of exiting, so a stray
  file never breaks a normal run. Unknown fields only warn, so files written for a newer version
  keep loading.

The theme supplies the ASCII palette while `ascii_colors` is left at `distro`. Any explicit
`ascii_colors` value — a distro name or an index list — keeps controlling the logo, while labels
and values still follow the theme. That precedence means old configs that tune `ascii_colors`
keep their exact logo colors.

Custom layouts can reference the roles directly with `${title}`, `${label}`, `${value}`,
`${accent}`, `${key}`, `${separator}`, `${error}`, and `${warn}`. `NO_COLOR`, `--no-color`,
`--plain`, and `--json` behave exactly as they do without a theme.

### Theming Recipes

Ideas to get you started:
- **Minimal**: Disable ASCII art by piping input or using an empty custom ASCII, and keep only titles and distro within the `modules` array.
- **Screenshots**: Enable ASCII art, color swatches, CPU, GPU, resolution, and theme. Stick to `memory_percent=false` for clean numbers.
- **Monitoring**: Enable uptime, disks with `barinfo`, memory percent, and battery infobar.
- **Music Showcase**: Add the `song` module with a custom `key` like `Now Playing`, and keep color blocks bright.

---

## Scripting & Automation

infors plays nicely with automation:
- Use it in login shells to verify machine identity.
- Embed the output in status bars by capturing `infors` output and slicing the lines you need.
- Combine with cron or systemd timers to snapshot system info periodically.
- Pair with screenshot tools to publish desktop showcase posts with consistent styling.

When scripting, trim the `modules` array to only the collectors you need to reduce noise and speed up execution even further.

---

## Performance & Diagnostics

infors is optimized for speed, but you can fine-tune it:
- Run `infors --timing --only packages,theme,wm` to see exactly where time goes; a `yes` in the cache column means the value came from disk.
- The on-disk cache (see [Caching](#caching)) removes most of the cost of package counting on repeat runs; `--refresh` rebuilds it after installing packages.
- Disable heavy collectors (package counts, now playing) if you prefer bare minimum output.
- Keep ASCII art short to reduce terminal scrollback.
- Monitor configuration parse errors: infors prints descriptive messages for invalid JSONC syntax, including line numbers.
- When debugging, temporarily set `package_managers="off"` or remove the `colors` module to isolate problematic sections.

---

## Troubleshooting

- **Tool fails to start**: Check terminal output for parse errors. The message includes file paths and line numbers.
- **Missing blocks**: Make sure the module appears in `modules` and any related flag (like `package_managers`) isn't disabling the data.
- **Wrong ASCII art**: Verify `ascii_distro` is spelled correctly or set it to `"auto"`.
- **Incorrect colors**: Terminal themes can override ANSI colors; test in a default theme to confirm.
- **Package count is zero**: The manager might not be supported on your platform yet. Contributions are welcome.
- **Media info missing**: Make sure your player exposes MPRIS (Linux) or the relevant Windows API. Not every application provides hooks.
- **Battery not detected**: Desktop systems without batteries should disable the block. For laptops, ensure the OS power subsystem is accessible.
- **Windows path issues**: Run the terminal as the same user that installed infors so the config directory resolves correctly.

Deleting any config file forces infors to regenerate it on the next run, restoring defaults without manual editing.

---

## Frequently Asked Questions

- **Does infors support macOS?** Yes — macOS 11+ has a full native backend (see [Supported platforms](#supported-platforms)).
- **Can I show multiple disks?** Yes. `disk_display` applies to every detected mount. Customize subtitles via `disk_subtitle`.
- **How do I highlight GPU vendors?** Adjust the `key` in the `modules` array or use the ASCII art colors to accent hardware lines.
- **Is there a way to localize labels?** Absolutely. Set the `key` field in the `modules` array to any text you like (ASCII recommended).
- **Why is temperature missing?** Sensors may require elevated permissions or additional packages. Toggle `cpu_show_temp` off if temperatures are unavailable.

---

## Contributing

1. Fork the repo.
2. Create a feature branch: `git checkout -b feature/my-feature`.
3. Make your changes. Keep modules documented and configurations commented.
4. Run tests or `cargo fmt`/`cargo clippy` if applicable.
5. Commit with a descriptive message: `git commit -m 'feat: add my feature'`.
6. Push to your fork and open a Pull Request.

We welcome clean PRs, detailed documentation, and new collectors. Please open an issue before adding large features to coordinate design.

---

## Support

If you find infors valuable, consider supporting development:
- [PayPal](https://www.paypal.com/paypalme/RDarvishifar)
- **BTC:** `bc1qsmvxpn79g6wkel3w67k37r9nvzm5jnggeltxl6`
- **ETH/BNB/MATIC:** `0x8613aD01910d17Bc922D95cf16Dc233B92cd32d6`
- **USDT/TRON:** `TGNru3vuDfPh5zBJ31DKzcVVvFgfMK9J48`
- **DOGE:** `D8U25FjxdxdQ7pEH37cMSw8HXBdY1qZ7n3`

---

## License

[MIT](./LICENSE) License © [Unanimous-Inc](https://github.com/Unanimous-Inc)

---

## Inspiration

- [Neofetch](https://github.com/dylanaraps/neofetch)
- [Fastfetch](https://github.com/fastfetch-cli/fastfetch)
- [Rust](https://www.rust-lang.org/) — the foundation of infors

---

## Appendix

### Default Modules Example

Below is a trimmed example of the default `modules` section. Your generated file includes inline comments for every entry.

```jsonc
{
  "modules": [
    "break",
    { "type": "custom", "format": "== System ==" },
    { "type": "titles", "key": "User" },
    { "type": "distro", "key": "Distro" },
    { "type": "kernel", "key": "Kernel" },
    { "type": "uptime", "key": "Uptime" },
    { "type": "packages", "key": "Packages" },
    { "type": "shell", "key": "Shell" },
    { "type": "cpu", "key": "CPU" },
    { "type": "gpu", "key": "GPU" },
    { "type": "memory", "key": "Memory" },
    { "type": "disk", "key": "Disk" },
    { "type": "battery", "key": "Battery" },
    { "type": "colors", "key": "" }
  ]
}
```

### Color Index Reference

ANSI color indexes used in `ascii_colors`:
- `0` Black
- `1` Red
- `2` Green
- `3` Yellow
- `4` Blue
- `5` Magenta
- `6` Cyan
- `7` White
- `8` Bright Black (Gray)
- `9` Bright Red
- `10` Bright Green
- `11` Bright Yellow
- `12` Bright Blue
- `13` Bright Magenta
- `14` Bright Cyan
- `15` Bright White

### Glossary

- **Collector**: Module that queries the system for data (CPU info, disk stats, etc.).
- **JSONC**: JSON with `//` comments, the format used for infors configuration.
- **Block**: A single line or section in the infors output (CPU, Memory, etc.).
- **Palette**: The set of colors used to render ASCII art and color swatches.
- **Module entry**: A string or object in the `modules` array that controls which collector runs and how it is labeled.
