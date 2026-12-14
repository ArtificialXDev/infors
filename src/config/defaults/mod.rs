/// Default configuration for the combined `config.jsonc` file.
///
/// The JSONC format accepts both standard JSON and `//` comments, mirroring what Fastfetch ships.
/// Users can keep everything in one place while still enjoying inline descriptions.
pub const DEFAULT_CONFIG: &str = r#"// ===============================
// config.jsonc - Unified configuration for infors
//
// This file combines the previous flags.ron, toggles.ron, and print_layout.ron files.
// Edit the sections below to customize appearance, enabled modules, and output ordering.
// ===============================
{
    // Editor validation/autocomplete (see schema.json in the repository).
    "$schema": "https://raw.githubusercontent.com/Unanimous-Inc/infors/main/schema.json",

    // Color theme applied to labels, values, and the ASCII art palette.
    // Options: "default", "catppuccin-mocha", "catppuccin-latte", "gruvbox-dark",
    //          "nord", "tokyo-night", "dracula", "solarized-dark", "monochrome"
    // Every *.jsonc file in the `themes` directory next to this file adds a theme
    // and shadows a bundled one with the same name.
    // Override per run with --theme <name>; `infors --list-themes` previews them.
    // An explicit "ascii_colors" value still wins over the theme for the logo.
    "theme": "default",

    // -------------------------------
    // flags - Display and formatting options
    // -------------------------------
    "flags": {
        // Select which distribution's ASCII art to display.
        // "auto" picks your current distro, any other value selects a specific artwork.
        // Options: "auto" or a distribution name
        "ascii_distro": "auto",

        // Choose the color palette for the ASCII art and color blocks.
        // Use "distro" for automatic colors or a comma-separated list of numbers.
        // Options: "distro" or eg. "0,2,3,1,5,4"
        "ascii_colors": "distro",

        // Path to a custom ASCII art file. Leave blank to use the built-in art.
        // Options: "" or a file path
        "custom_ascii_path": "",

        // How to display battery information.
        // Options: "off", "bar", "infobar", "barinfo"
        "battery_display": "off",

        // String used to draw color blocks in the palette preview.
        "color_blocks": "●",

        // Show the brand name of your CPU.
        // options: true or false
        "cpu_brand": true,

        // Show the number of CPU cores.
        // options: true or false
        "cpu_cores": true,

        // Show the CPU frequency.
        // options: true or false
        "cpu_frequency": true,

        // Show the current CPU speed.
        // options: true or false
        "cpu_speed": true,

        // Which temperature unit to use for CPU temperature.
        // Options: "C", "F"
        "cpu_temp": "C",

        // Show the CPU temperature.
        // options: true or false
        "cpu_show_temp": false,

        // Show the version of your desktop environment.
        // options: true or false
        "de_version": true,

        // How much detail to show about your operating system.
        // Options: "name", "name_version", "name_arch", "name_model", "name_model_version", "name_model_arch", "name_model_version_arch"
        "distro_display": "name",

        // How to display disk usage information.
        // Options: "info", "percentage", "infobar", "barinfo", or "bar".
        "disk_display": "info",

        // What label to show for each disk.
        // Options: "name", "dir", "none", "mount"
        "disk_subtitle": "dir",

        // Mount points to report in the disk module. Empty means every real mount.
        // Example: ["/", "/home"]
        "disk_paths": [],

        // Show memory usage as a percentage.
        // options: true or false
        "memory_percent": true,

        // Which unit to use for memory display.
        // Options: "mib", "gib", "kib"
        "memory_unit": "mib",

        // How to display package manager information.
        // Options: "off", "on", "tiny"
        "package_managers": "tiny",

        // Show the display's refresh rate.
        // options: true or false
        "refresh_rate": true,

        // Show the full path to your shell.
        // options: true or false
        "shell_path": false,

        // Show the version of your shell.
        // options: true or false
        "shell_version": true,

        // How to display system uptime.
        // Options: "full", "tiny", or "seconds".
        "uptime_shorthand": "tiny",

        // How to display os age.
        // Options: "full", "tiny", or "seconds".
        "os_age_shorthand": "tiny"
    },

    // -------------------------------
    // cache - Optional on-disk cache for slow collectors
    // -------------------------------
    // Cached values are treated as a hint: a missing, corrupt or expired entry
    // simply falls back to reading the system. Dynamic data (disk, memory,
    // uptime, song, battery, ...) is never cached.
    "cache": {
        // Set to false to always collect everything live.
        "enabled": true,

        // Per-collector lifetime in seconds. Supported: "packages", "theme", "wm", "wsl".
        "ttl_seconds": { "packages": 86400, "theme": 3600, "wm": 3600, "wsl": 86400 },

        // Cache directory override. Empty uses the platform cache dir
        // (Linux: $XDG_CACHE_HOME/infors, Windows: %LOCALAPPDATA%\infors\cache).
        "dir": "",

        // Size cap for the whole cache in bytes (default 1 MiB = 1048576).
        // A write that would exceed it reclaims expired entries first, then
        // evicts the oldest ones, so the cache can never grow unboundedly.
        // Set it to 0 to stop the cache from writing anything at all.
        "max_bytes": 1048576
    },

    // Optional logo overrides: custom ASCII source and spacing.
    // "logo": {
    //     "type": "file",
    //     "source": "~/.config/infors/logo.txt",
    //     "padding": { "top": 0, "right": 4, "left": 0 }
    // },

    // -------------------------------
    // modules - Output order and custom rows
    // -------------------------------
    "modules": [
        { "type": "custom", "format": "${separator}╭─────────────────────${accent}System${value}─────────────────────╮" },
        { "type": "titles", "key": "${separator}│${accent} ╭:"},
        // { "type": "os", "key": "${c16}│${c1} ├OS"},
        { "type": "distro", "key": "${separator}│${accent} ├:"},
        { "type": "kernel", "key": "${separator}│${accent} ├:"},
        { "type": "packages", "key": "${separator}│${accent} ├󰏖:"},
        { "type": "shell", "key": "${separator}│ ${accent}├:"},
        { "type": "wm", "key": "${separator}│${accent} ├:"},
        { "type": "de", "key": "${separator}│${accent} ├󰇄:"},
            { "type": "song", "key": "${separator}│${accent} ├"},
        { "type": "theme", "key": "${separator}│${accent} ├󰸌:"},
        { "type": "colors", "key": "${separator}│${accent} ╰:"},
        { "type": "custom", "format": "${separator}╰────────────────────────────────────────────────╯" },
        // "break",
        { "type": "custom", "format": "${separator}╭────────────────────${accent}Hardware${value}────────────────────╮" },
        { "type": "model", "key": "${separator}│${accent} ╭:"},
        { "type": "cpu", "key": "${separator}│${accent} ├:"},
        { "type": "gpu", "key": "${separator}│${accent} ├:"},
        { "type": "disk", "key": "${separator}│${accent} ├󰋊:"},
        { "type": "resolution", "key": "${separator}│${accent} ├󱄄:"},
        // { "type": "battery", "key": "${separator}│${accent} ├:"},
        { "type": "memory", "key": "${separator}│${accent} ╰:"},
        { "type": "custom", "format": "${separator}╰────────────────────────────────────────────────╯" },
        // "break",
        { "type": "custom", "format": "${separator}╭───────────────────${accent}Age/Uptime${value}───────────────────╮" },
        { "type": "os_age", "key": "${separator}│${accent} ╭󱦟 OS Age"},
        { "type": "uptime", "key": "${separator}│${accent} ╰󱫐 Uptime"},
        { "type": "custom", "format": "${separator}╰────────────────────────────────────────────────╯" }
    ]
}

"#;
