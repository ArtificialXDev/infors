# Changelog

All notable changes to infors are documented here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and the project uses
[Semantic Versioning](https://semver.org/).

## [Unreleased]

### Added

- Optional on-disk cache for the slow collectors (`packages`, `theme`, `wm`) with the `cache` config section
  (`enabled`, `ttl_seconds`, `dir`) and the `--no-cache`, `--refresh` and `--cache-dir <path>` flags.
  Dynamic values (disk, memory, uptime, song, battery, CPU frequency) are never cached; corrupt, truncated or
  older-schema entries are ignored and rewritten, and writes are atomic.
- `--timing` prints a stable per-module wall-time table (module, milliseconds, cache hit) to stderr, keeping
  stdout clean for pipes and `--json`.
- Bundled color themes: `default`, `catppuccin-mocha`, `catppuccin-latte`, `gruvbox-dark`, `nord`,
  `tokyo-night`, `dracula`, `solarized-dark`, and `monochrome`. Select one with `--theme <name>` or
  the top-level `theme` config key; `--list-themes` previews them and `--no-theme` forces the default.
  Themes recolor labels, values, and the ASCII palette, while an explicit `ascii_colors` value still wins.
- `infors config` subcommands: `path` (with `--shell`), `init` (`--force`), `check`, `edit`, `show`, `schema`.
- `infors config check` reports parse errors as `file:line:column` with the offending key and a hint; unknown keys and modules are non-fatal warnings with "did you mean" suggestions.
- `infors config show` prints the effective configuration (defaults + file + CLI flags) as JSONC.
- Shell completions and `--help` now cover the `config` subcommands.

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
