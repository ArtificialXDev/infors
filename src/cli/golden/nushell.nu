# nushell completion for infors
module completions {
    def "nu-complete infors commands" [] { [ 'config' 'cache' ] }
    def "nu-complete infors actions" [] { [ 'path' 'init' 'check' 'edit' 'show' 'schema' ] }
    def "nu-complete infors cache-actions" [] { [ 'stats' 'clear' 'prune' ] }
    def "nu-complete infors modules" [] { [ 'titles' 'os' 'distro' 'model' 'kernel' 'os_age' 'uptime' 'packages' 'shell' 'wm' 'de' 'cpu' 'gpu' 'memory' 'disk' 'resolution' 'theme' 'battery' 'song' 'colors' 'swap' 'icons' 'cursor' 'wm_theme' 'local_ip' 'terminal' 'locale' 'timezone' 'board' 'bios' 'boot_mode' 'virtualization' 'gpu_driver' 'battery_time' 'dark_mode' 'load' 'users' 'init' 'display_server' 'wsl' 'font' ] }
    def "nu-complete infors themes" [] { [ 'default' 'catppuccin-mocha' 'catppuccin-latte' 'gruvbox-dark' 'nord' 'tokyo-night' 'dracula' 'solarized-dark' 'monochrome' ] }
    def "nu-complete infors shells" [] { [ 'bash' 'zsh' 'fish' 'powershell' 'nushell' 'elvish' ] }

    export extern infors [
        --version(-V)                   # Print version information and exit
        --help(-h)                      # Show this help message and exit
        --list-options(-l)              # Show all available config options and values
        --list-modules                  # List every module name accepted in the layout
        --completions: string@"nu-complete infors shells" # Print shell completions (bash, zsh, fish, powershell, nushell, elvish)
        --init(-i)                      # Create the default config file in ~/.config/infors/
        --reinit(-r)                    # Reinitialize the config file to defaults
        --config: string                # Load configuration from a custom file
        --no-config                     # Ignore config files and use built-in defaults
        --donut                         # Spin the ASCII logo as a 3D donut (Ctrl+C to exit)
        --json                          # Print collected system info as JSON and exit
        --timing                        # Print per-module wall time to stderr
        --no-cache                      # Disable the on-disk cache for this run
        --refresh                       # Ignore cached values and rewrite the cache
        --cache-dir: string             # Override the cache directory
        --no-color                      # Disable ANSI colors in the output
        --plain                         # Disable ANSI colors in the output
        --theme: string@"nu-complete infors themes" # Use a color theme, bundled or from the themes dir
        --list-themes                   # List every theme with its source and preview line
        --no-theme                      # Ignore config/CLI themes and use the built-in default
        --modules: string@"nu-complete infors modules" # Build the layout from a module list (comma-separated)
        --only: string@"nu-complete infors modules" # Render only listed modules (comma-separated)
        --hide: string@"nu-complete infors modules" # Hide listed modules (comma-separated)
        --ascii_distro: string          # Override detected distro (e.g., ubuntu, arch, arch_small)
        --ascii_colors: string          # Override color palette (e.g., 2,7,3 or "distro")
        --custom_ascii_path: string     # Use ASCII art from the given file path
        --battery-display: string       # Battery output style (off, bar, infobar, barinfo)
        --disk-display: string          # Disk output style (info, percentage, infobar, barinfo, bar)
        --disk-subtitle: string         # Disk subtitle (name, dir, none, mount)
        --disk-path: string             # Limit the disk module to specific mount points
        --memory-unit: string           # Force memory unit (kib, mib, gib)
        --packages: string              # Package summary verbosity (off, on, tiny)
        --package-managers: string      # Package summary verbosity (off, on, tiny)
        --uptime: string                # Uptime shorthand (full, tiny, seconds)
        --os-age: string                # OS age shorthand (full, tiny, seconds)
        --distro-display: string        # Distro detail level (name, name_version, ...)
        --color-blocks: string          # Glyph used for color swatches
        --cpu-temp-unit: string         # CPU temperature unit (C, F, off)
        --memory-percent
        --no-memory-percent
        --cpu-show-temp
        --no-cpu-show-temp
        --cpu-speed
        --no-cpu-speed
        --cpu-frequency
        --no-cpu-frequency
        --cpu-cores
        --no-cpu-cores
        --cpu-brand
        --no-cpu-brand
        --shell-path
        --no-shell-path
        --shell-version
        --no-shell-version
        --refresh-rate
        --no-refresh-rate
        --de-version
        --no-de-version
        command?: string@"nu-complete infors commands" # Manage config.jsonc
    ]

    export extern "infors config" [
        action?: string@"nu-complete infors actions" # Print, validate, edit or show the config
        --config: string                # Load configuration from a custom file
        --no-config                     # Ignore config files and use built-in defaults
    ]

    export extern "infors config path" [
        --config: string                # Load configuration from a custom file
        --no-config                     # Ignore config files and use built-in defaults
        --shell                         # Print an export line
    ]

    export extern "infors config init" [
        --config: string                # Load configuration from a custom file
        --no-config                     # Ignore config files and use built-in defaults
        --force(-f)                     # Overwrite existing config
    ]

    export extern "infors config check" [
        --config: string                # Load configuration from a custom file
        --no-config                     # Ignore config files and use built-in defaults
    ]

    export extern "infors config edit" [
        --config: string                # Load configuration from a custom file
        --no-config                     # Ignore config files and use built-in defaults
    ]

    export extern "infors config show" [
        --config: string                # Load configuration from a custom file
        --no-config                     # Ignore config files and use built-in defaults
    ]

    export extern "infors config schema" [
        --config: string                # Load configuration from a custom file
        --no-config                     # Ignore config files and use built-in defaults
    ]

    export extern "infors cache" [
        action?: string@"nu-complete infors cache-actions" # Inspect and clear the collector cache
        --config: string                # Load configuration from a custom file
        --no-config                     # Ignore config files and use built-in defaults
        --cache-dir: string             # Override the cache directory
    ]

    export extern "infors cache stats" [
        --config: string                # Load configuration from a custom file
        --no-config                     # Ignore config files and use built-in defaults
        --cache-dir: string             # Override the cache directory
    ]

    export extern "infors cache clear" [
        --config: string                # Load configuration from a custom file
        --no-config                     # Ignore config files and use built-in defaults
        --cache-dir: string             # Override the cache directory
        --collector: string             # Delete this collector's entry (repeatable)
        --all                           # Delete every cached entry
        --yes(-y)                       # Delete everything without a target
    ]

    export extern "infors cache prune" [
        --config: string                # Load configuration from a custom file
        --no-config                     # Ignore config files and use built-in defaults
        --cache-dir: string             # Override the cache directory
    ]
}
export use completions *
