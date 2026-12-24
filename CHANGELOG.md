# Changelog

All notable changes to infors are documented here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and the project uses
[Semantic Versioning](https://semver.org/).

## [Unreleased]

### Added

- CI now has a Linux `nix` job that builds `flake.nix` with `nix build`, so the flake is checked on
  every push and pull request instead of drifting.

### Changed

- The `bash`, `zsh` and `fish` completions now complete module names for `--modules`,
  `--only` and `--hide`, theme names for `--theme` and the six supported shells for `--completions`,
  matching the powershell, nushell and elvish scripts.
- The README now opens with a screenshot strip, a plain-language introduction and a single top-level
  Install section, and its Windows captures are named for the OS they show.
- The README now counts 53 detected distributions, lists `wsl` among the extra modules and cached
  collectors, says FreeBSD is not built or tested in CI, adds macOS to the test matrix, and names the
  exact Windows executable filename.
- Release builds no longer produce, package or list Windows binaries; Windows installs go through
  WSL, where the `wsl` module reports the Windows build behind it. Assets on already-published
  releases are unchanged.
- `flake.nix` now depends on `pkgs.libX11` and `pkgs.libXrandr` directly instead of the deprecated
  `pkgs.xorg` package set.

### Fixed

- `--donut` now shows the distro logo instead of a generic shaded ring. The ASCII logo is rasterised
  once per run into an ink mask and that mask drives the brightness, so Arch's "A", Debian's swirl and
  NixOS's lambda read as silhouettes while the logo turns in 3D over the spinning torus.
- The MIT `LICENSE` names ArtificialXDev as the copyright holder instead of a stale handle.
- `--completions` with an unsupported shell now exits 1 instead of 0, so a script that checks the
  status no longer treats the error message as a completion script.
- `--cpu-temp-unit` now rejects unknown values with a usage error; any single character used to be
  accepted silently and stored as the unit. Only `C`/`celsius`, `F`/`fahrenheit` and `off`/`none`
  are accepted.
- The `powershell`, `nushell` and `elvish` completions now offer the documented cache globals
  (`--config`, `--no-config`, `--cache-dir`) on every `cache` subcommand.
- `--disk-path <list>` now appears in `--help`; the flag was accepted by the parser and documented in
  the README and manual, but hidden from the help output.
- `infors cache clear` and `infors cache prune` now exit 1 when an entry could not be removed; the
  warning was already printed, but the command still reported success.
- `--modules`, `--only` and `--hide` now reject unknown module names with a usage error and a "did
  you mean" hint instead of silently accepting them.
- `--custom_ascii_path` now fails with a usage error when the named file cannot be read.
- `--ascii_colors` now rejects values that mix a distro name with numeric indices, and indices
  outside 0-15, instead of accepting them silently.

## [2.1.0] - 2026-12-14

Nine bundled color themes plus your own, a first-class `config` toolkit, and an opt-in collector
cache with `--timing`, on top of much wider coverage: 50 distributions detected from os-release, a
rewritten package counter, and new macOS and FreeBSD backends. The release binary is also 70%
smaller than 2.0.0's, and the repository now carries a Nix flake and a Docker image alongside the
packages.

### Added

- Bundled color themes: `default`, `catppuccin-mocha`, `catppuccin-latte`, `gruvbox-dark`, `nord`,
  `tokyo-night`, `dracula`, `solarized-dark`, and `monochrome`. Select one with `--theme <name>` or
  the top-level `theme` config key; `--list-themes` previews them and `--no-theme` forces the default.
  Themes recolor labels, values, and the ASCII palette, while an explicit `ascii_colors` value still wins.
- User-defined themes: every `*.jsonc` file in `$XDG_CONFIG_HOME/infors/themes`
  (`%APPDATA%\infors\themes` on Windows, or any directory named by `INFORS_THEMES_DIR`) becomes a
  palette for `--theme` and the `theme` config key, with the same `name`, `description` and `palette`
  fields as the bundled themes. A user file shadows a bundled theme of the same name; missing colors
  fall back to the default palette with one warning; unreadable, non-UTF-8 or wrongly typed files are
  reported with the file name, field and expected type and are skipped instead of aborting the run.
  `--list-themes` marks every theme `bundled` or `user`, and `assets/example-theme.jsonc` documents
  the format.
- `infors config` subcommands: `path` (with `--shell`), `init` (`--force`), `check`, `edit`, `show`, `schema`.
- `infors config check` reports parse errors as `file:line:column` with the offending key and a hint; unknown keys and modules are non-fatal warnings with "did you mean" suggestions.
- `infors config show` prints the effective configuration (defaults + file + CLI flags) as JSONC.
- Shell completions and `--help` now cover the `config` subcommands.
- Shell completions for `powershell`, `nushell` and `elvish` join `bash`, `zsh` and `fish`, all rendered
  from the same option table that generates `--help`: every script covers each flag, both halves of every
  boolean toggle and the `config` subcommands with their flags, and the three new scripts also complete
  module names and bundled theme names as values.
- Optional on-disk cache for the slow collectors (`packages`, `theme`, `wm`) with the `cache` config section
  (`enabled`, `ttl_seconds`, `dir`) and the `--no-cache`, `--refresh` and `--cache-dir <path>` flags.
  Dynamic values (disk, memory, uptime, song, battery, CPU frequency) are never cached; corrupt, truncated or
  older-schema entries are ignored and rewritten, and writes are atomic.
- `infors cache stats` — per collector: entries, bytes, oldest/newest age, configured TTL and
  state (`live`, `expired`, `corrupt`, `stale-schema`, `unknown`), then a one-line total, the
  configured size cap and a running eviction counter. Corrupt, truncated and older-schema files
  are reported as reclaimable instead of live.
- `infors cache prune` — deletes entries that are expired, corrupt, older-schema, or belong to a
  collector that is no longer cached, and reports the bytes reclaimed. Safe to run while another
  `infors` writes the same directory.
- `infors cache clear [--all] [--collector <name>]... [--yes]` — deletes the selected entries. With
  no target it prints what it would remove and exits non-zero; `--yes` alone clears everything.
- `cache.max_bytes` in the `cache` config section (default 1 MiB) caps the whole cache directory: a
  write that would exceed it reclaims expired entries first, then evicts the oldest, and `0` stops
  the cache from writing at all.
- `--timing` prints a stable per-module wall-time table (module, milliseconds, cache hit) to stderr, keeping
  stdout clean for pipes and `--json`.
- Table-driven distro detection off `/etc/os-release` (plus `lsb-release`, OpenWrt and Termux
  fallbacks): `ID`, `ID_LIKE` chains, `NAME`, `PRETTY_NAME`, `VERSION`, `VERSION_ID`,
  `VERSION_CODENAME` and `ANSI_COLOR` are parsed per os-release(5), and unknown distros fall back to
  the generic Tux logo showing their pretty name. Newly covered: Ubuntu flavours (Kubuntu, Lubuntu,
  Xubuntu, Ubuntu MATE, Ubuntu Budgie, Ubuntu Studio, Edubuntu, Ubuntu Kylin, Ubuntu Unity), KDE neon,
  Pop!_OS, elementary, Zorin, Linux Mint, Kali, Parrot, Raspberry Pi OS, MX, deepin, Debian, Fedora,
  Nobara, Bazzite, the RHEL family (RHEL, CentOS Stream, AlmaLinux, Rocky, Oracle Linux,
  Amazon Linux), openSUSE Leap/Tumbleweed, SLES, Alpine, NixOS, Gentoo, Void, Slackware, Solus,
  Guix, Clear Linux, SteamOS, Asahi, CachyOS, Artix, EndeavourOS, Garuda, Manjaro and Termux.
- New bundled logos for Gentoo, Void, Slackware, Solus, Guix, Raspberry Pi OS, Kubuntu/Lubuntu/Xubuntu/
  Ubuntu MATE/Budgie/Studio/Kylin/Unity, Oracle Linux, SLES, SteamOS, Asahi, CachyOS, Nobara, Bazzite
  and Termux, plus distro aliases for `--ascii_distro` (`mint`, `pop`, `tumbleweed`, `rhel`, `ol`,
  `raspios`, `cachy os`, …).
- WSL detection (`WSL_DISTRO_NAME`, `/proc/version`): the distro line names the WSL distro and the new
  `wsl` module reports the Windows build, e.g. `Windows 11 build 22631 (WSL 2)`. The value is cached.
- Package counting now also covers `nix`, `guix`, `pkg` (Termux) and snap/flatpak app directories, and
  probes databases on disk instead of walking `PATH` per manager; `rpm` and `xbps` are the only two
  managers still shelled out to.
- macOS and FreeBSD backends: cfg-gated module trees that supply the same module surface as Linux
  (os, distro, model, kernel, cpu, memory, disk, gpu, uptime, os_age, battery, shell, song, packages,
  title, desktop), shared sysctl/command helpers, an Apple ASCII logo, and pure parsers with fixture
  tests that also run on Linux. The README, manual and man page now carry a supported-platforms table
  that states plainly what CI runs: Linux, Windows and macOS, with FreeBSD cross-compiled and linted
  but never executed.
- Packaging beyond the release archives: a `flake.nix` that builds the crate against `libX11` and
  `libXrandr` with nixpkgs pinned by revision, exposing `apps.default` and a `devShells.default` that
  carries the toolchain and those libraries, and a multi-stage `Dockerfile` that compiles on
  `rust:1.88-slim-bookworm` and ships the binary on `debian:bookworm-slim` with only `libx11-6` and
  `libxrandr2` added, running as an unprivileged user with `infors` as the entrypoint; `.dockerignore`
  keeps `target/`, `.git/` and the test fixtures out of the build context. The README documents both
  plus a fully static `x86_64-unknown-linux-musl` build, which needs musl builds of both X11 libraries
  and fails at link time on a glibc host without them. All three are Linux-only: FreeBSD stays
  cross-compiled and linted with no packaged artifact.

### Changed

- CI: `fmt`, `clippy -D warnings`, `doc` and the `test` matrix now run as separate jobs on Linux,
  Windows and macOS, joined by a pinned 1.88 MSRV leg, end-to-end CLI tests against the real binary,
  schema validation of `--json` output, `cargo-deny` with a weekly advisory run, and an lcov coverage
  artifact on pull requests.
- CI: the release pipeline gained `workflow_dispatch` with `build-only`, `publish-only` and `full`
  modes, so a failed crates.io publish can be retried without pushing the tag again; publishing is
  gated on the tag's own `Cargo.toml` and on a successful build, packaging-tool versions are pinned,
  and every third-party action is pinned to a full commit SHA.
- Dependabot keeps cargo and GitHub Actions dependencies current on a weekly schedule.
- The release profile now sets `opt-level = "s"`, `lto = "fat"`, `codegen-units = 1` and
  `strip = "symbols"`: together with the dependency removal below, the release binary on x86_64 Linux
  went from 4,441,648 to 1,328,688 bytes, 70% smaller. Startup does not improve and was not expected
  to — a run is dominated by `/proc` reads, not by binary size or page faults. `panic = "abort"` was
  measured and left out because it turns a panic exit into `SIGABRT` with a core dump.
- CI now lints every workflow and the shell in its `run:` steps with actionlint, with shellcheck
  enabled.

### Fixed

- Shell completions: the `fish` completion for `config edit` stored the user's `$VISUAL`/`$EDITOR`
  path where it should have kept the literal "Open the config in $VISUAL/$EDITOR", because fish
  expands `$NAME` inside double quotes when a script is sourced. Every fish description is now
  escaped.
- A piped logo is stripped of every escape sequence, not only SGR color codes: an OSC window title or
  an `ESC [2K` used to be echoed into the layout and skew the alignment.
- `--donut` emitted a trailing ANSI reset in plain output (piped, or with `NO_COLOR` set); the reset
  is now gated on the same conditions as the colored frames, so plain output stays byte-identical.

### Removed

- The `regex` crate, and with it `regex-automata`, `regex-syntax` and `aho-corasick` — 39 locked
  packages become 35. It existed only to strip SGR codes from colored output and is replaced by a
  hand-written single-pass byte scanner in `src/ansi.rs` that the output path and the donut renderer
  share, in place of the duplicate the donut kept privately. Anything that vendors infors no longer
  pulls in a regex engine.

## [2.0.0] - 2026-12-12

The biggest release so far: a modernized CLI, 20 new pluggable modules, machine-readable
output, and the `--donut` easter egg.

### Added

- `--json` prints the collected system information as structured JSON for scripts and status bars.
- `--modules <list>` composes a layout on the fly; `--list-modules` lists every accepted module name.
- `--completions bash|zsh|fish` prints shell completions.
- `--no-color` / `--plain` flags, plus `NO_COLOR` support for the normal output and the donut.
- `--disk-path <list>` (and the `disk_paths` config key) selects which mount points the disk module reports.
- `--donut`: spins the ASCII logo as a textured 3D torus with the distro palette. Works with piped
  ASCII input and prints a single plain frame when output is piped.
- 20 pluggable info modules: `swap`, `icons`, `cursor`, `wm_theme`, `local_ip`, `terminal`, `locale`,
  `timezone`, `board`, `bios`, `boot_mode`, `virtualization`, `gpu_driver`, `battery_time`,
  `dark_mode`, `load`, `users`, `init`, `display_server`, `font`.
- JSON Schema (`schema.json`) shipped with the repository and referenced from the generated config.
- CI workflow running formatting, clippy and tests on Linux and Windows.
- Package counting for `apk`, `emerge`, `xbps`, `eopkg`, and `pacman` on Windows (MSYS2).
- Project-local verification skills under `.opencode/skills/` (CLI journeys and the exhaustive
  `get_bar` invariant).

### Changed

- The repository moved to **Unanimous-Inc/infors**; every link, packaging manifest, and man page
  now points at the new home.
- All crate dependencies were refreshed, and platform-specific ones (`winapi`, `libc`) are scoped
  to their targets.
- Configuration defaults are now unified with the shipped `config.jsonc`, and missing keys fall
  back to the documented defaults instead of serde's type defaults.
- Invalid configuration values produce warnings instead of silently falling back.
- Output is rendered sequentially, so the same text goes to a terminal, a file, or a pipe.
- The disk module reports every real mounted filesystem by default (pseudo, container and network
  filesystems are filtered), instead of only `/`.
- `--version` also accepts `-V`, matching the help text.
- CLI errors now exit non-zero; `main` uses the error codes from argument parsing and config loading.
- Version bumped to 2.0.0: default output changes (disk listing, renderer, unified defaults) are
  visible behavior changes even though the CLI surface is backward compatible.

### Fixed

- Tall ASCII logos were overwritten by blank filler lines when the logo was taller than the info block.
- `infors | head` panicked on a broken pipe; `SIGPIPE` is now restored to its default on Unix.
- `get_bar` underflowed for percentages above 107 (panic in debug, huge allocation in release); it
  now clamps to a full bar, guarded by an exhaustive test over every `u8`.
- Invalid or missing config files panicked with a backtrace; they now print a message and exit `1`.
- The documented `logo.source` and `logo.padding` options were parsed but ignored; they now work.
- `memory_percent` was missing from the generated default config.
- `-V` was advertised in the help but rejected by the parser.

### Removed

- Unused `rand` and `use` dependencies.
- Deprecated `atty` (replaced with `std::io::IsTerminal`).

## [1.0.4] - 2025-10-25

- Previous release: neofetch-style system info with modular layout, JSONC configuration,
  Linux and Windows backends, AUR/COPR packaging.
