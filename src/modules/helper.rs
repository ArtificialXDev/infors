use crate::config;
use std::collections::{HashMap, HashSet};

/// Captures configuration overrides controlled by CLI switches.
#[derive(Default, Debug, Clone)]
pub struct CliOverrides {
    pub flags: HashMap<String, String>,
    pub only_modules: Option<Vec<String>>,
    pub hide_modules: HashSet<String>,
    pub config_path: Option<String>,
    pub use_defaults: bool,
    pub donut: bool,
    pub no_color: bool,
    pub theme: Option<String>,
    pub no_theme: bool,
    pub json: bool,
    pub modules: Option<Vec<String>>,
    pub no_cache: bool,
    pub refresh: bool,
    pub cache_dir: Option<String>,
    pub timing: bool,
}

impl CliOverrides {
    fn set_bool(&mut self, key: &str, value: bool) {
        self.flags.insert(
            key.to_string(),
            if value { "true" } else { "false" }.to_string(),
        );
    }

    fn set_string(&mut self, key: &str, value: String) {
        self.flags.insert(key.to_string(), value);
    }
}

/// Parses command-line arguments and returns CLI overrides.
///
/// Exits early with `Err(code)` when a flag performs an action such as
/// `--help` (code `0`) or reports a usage error (code `1`).
pub fn handle_args<I: Iterator<Item = String>>(mut args: I) -> Result<CliOverrides, i32> {
    let mut overrides = CliOverrides::default();

    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--version" | "-v" | "-V" => {
                println!("{} {}", env!("CARGO_PKG_NAME"), env!("CARGO_PKG_VERSION"));
                return Err(0);
            }
            "--help" | "-h" => {
                print_help();
                return Err(0);
            }
            "--list-options" | "-l" => {
                list_options();
                return Err(0);
            }
            "--list-modules" => {
                for name in crate::core::module_names() {
                    println!("{name}");
                }
                return Err(0);
            }
            "--completions" => {
                let shell = expect_value(&mut args, "--completions")?;
                let rendered = completions(&shell);
                print!("{rendered}");
                if !rendered.ends_with('\n') {
                    println!();
                }
                return Err(0);
            }
            "--init" | "-i" => {
                let results = config::ensure_config_files_exist();
                for (file, created) in results {
                    if created {
                        println!("✅ Created missing config: {file}");
                    } else {
                        println!("✔️ Config already exists: {file}");
                    }
                }
                return Err(0);
            }
            "--reinit" | "-r" => {
                let result = config::delete_config_files();
                for (file, ok) in result {
                    println!(
                        "{} {}\n use --help for more info",
                        if ok {
                            "🗑️ Deleted"
                        } else {
                            "⚠️ Failed to delete"
                        },
                        file
                    );
                }

                let result = config::generate_config_files();
                for (file, ok) in result {
                    println!(
                        "{} {}\n use --help for more info",
                        if ok {
                            "✅ Generated"
                        } else {
                            "⚠️ Failed to generate"
                        },
                        file
                    );
                }
                return Err(0);
            }
            "--config" => {
                let val = expect_value(&mut args, "--config")?;
                overrides.use_defaults = false;
                overrides.config_path = Some(val);
            }
            "config" => {
                let rest: Vec<String> = args.collect();
                let (sub_args, flag_args) = split_config_args(&rest);

                let extra = handle_args(flag_args.into_iter())?;
                merge_overrides(&mut overrides, extra);

                return match config::cli::parse(
                    &sub_args,
                    overrides.config_path.as_deref(),
                    overrides.use_defaults,
                ) {
                    Ok(Some(command)) => {
                        let code = config::cli::run(&command, &overrides);
                        Err(code)
                    }
                    Ok(None) => {
                        println!("{}", config::cli::help());
                        Err(0)
                    }
                    Err(message) => {
                        println!("❌ {message}");
                        println!("⚠️ use `infors config --help` for more info");
                        Err(1)
                    }
                };
            }
            "cache" => {
                let rest: Vec<String> = args.collect();
                let (sub_args, flag_args) = split_cache_args(&rest);

                let extra = handle_args(flag_args.into_iter())?;
                merge_overrides(&mut overrides, extra);

                return match crate::cache::cli::parse(&sub_args) {
                    Ok(Some(command)) => {
                        let code = crate::cache::cli::run(&command, &overrides);
                        Err(code)
                    }
                    Ok(None) => {
                        print!("{}", crate::cache::cli::help());
                        Err(0)
                    }
                    Err(message) => {
                        println!("❌ {message}");
                        println!("⚠️ use `infors cache --help` for more info");
                        Err(1)
                    }
                };
            }
            "--no-config" => {
                overrides.use_defaults = true;
                overrides.config_path = None;
            }
            "--donut" => {
                overrides.donut = true;
            }
            "--json" => {
                overrides.json = true;
            }
            "--timing" => {
                overrides.timing = true;
            }
            "--no-cache" => {
                overrides.no_cache = true;
            }
            "--refresh" => {
                overrides.refresh = true;
            }
            "--cache-dir" => {
                let val = expect_value(&mut args, "--cache-dir")?;
                overrides.cache_dir = Some(val);
            }
            "--no-color" | "--plain" => {
                overrides.no_color = true;
            }
            "--theme" => {
                let val = expect_value(&mut args, "--theme")?;
                overrides.theme = Some(val);
            }
            "--no-theme" => {
                overrides.no_theme = true;
            }
            "--list-themes" => {
                let no_color = overrides.no_color
                    || std::env::var_os("NO_COLOR").is_some()
                    || std::env::args().any(|arg| arg == "--no-color" || arg == "--plain");
                let user_themes = crate::modules::theme::load_user_themes();
                for warning in user_themes.warnings() {
                    eprintln!("⚠️ {warning}");
                }
                print!(
                    "{}",
                    crate::modules::theme::list_themes(!no_color, &user_themes)
                );
                return Err(0);
            }
            "--modules" => {
                let val = expect_value(&mut args, "--modules")?;
                let modules = val
                    .split(',')
                    .map(|item| item.trim().to_string())
                    .filter(|item| !item.is_empty())
                    .collect::<Vec<_>>();
                overrides.modules = if modules.is_empty() {
                    None
                } else {
                    Some(modules)
                };
            }
            "--ascii_distro" => {
                let val = expect_value(&mut args, "--ascii_distro")?;
                overrides.set_string("ascii_distro", val);
            }
            "--ascii_colors" => {
                let val = expect_value(&mut args, "--ascii_colors")?;
                overrides.set_string("ascii_colors", val);
            }
            "--custom_ascii_path" => {
                let val = expect_value(&mut args, "--custom_ascii_path")?;
                overrides.set_string("custom_ascii_path", val);
            }
            "--battery-display" => {
                let val = expect_value(&mut args, "--battery-display")?;
                overrides.set_string("battery_display", val);
            }
            "--disk-display" => {
                let val = expect_value(&mut args, "--disk-display")?;
                overrides.set_string("disk_display", val);
            }
            "--disk-subtitle" => {
                let val = expect_value(&mut args, "--disk-subtitle")?;
                overrides.set_string("disk_subtitle", val);
            }
            "--disk-path" => {
                let val = expect_value(&mut args, "--disk-path")?;
                overrides.set_string("disk_paths", val);
            }
            "--memory-unit" => {
                let val = expect_value(&mut args, "--memory-unit")?;
                overrides.set_string("memory_unit", val);
            }
            "--packages" | "--package-managers" => {
                let val = expect_value(&mut args, arg.as_str())?;
                overrides.set_string("package_managers", val);
            }
            "--uptime" => {
                let val = expect_value(&mut args, "--uptime")?;
                overrides.set_string("uptime_shorthand", val);
            }
            "--os-age" => {
                let val = expect_value(&mut args, "--os-age")?;
                overrides.set_string("os_age_shorthand", val);
            }
            "--distro-display" => {
                let val = expect_value(&mut args, "--distro-display")?;
                overrides.set_string("distro_display", val);
            }
            "--color-blocks" => {
                let val = expect_value(&mut args, "--color-blocks")?;
                overrides.set_string("color_blocks", val);
            }
            "--cpu-temp-unit" => {
                let val = expect_value(&mut args, "--cpu-temp-unit")?;
                overrides.set_string("cpu_temp", val);
            }
            "--only" => {
                let val = expect_value(&mut args, "--only")?;
                let modules = val
                    .split(',')
                    .map(|item| item.trim().to_string())
                    .filter(|item| !item.is_empty())
                    .collect::<Vec<_>>();
                overrides.only_modules = if modules.is_empty() {
                    None
                } else {
                    Some(modules)
                };
            }
            "--hide" => {
                let val = expect_value(&mut args, "--hide")?;
                for entry in val.split(',') {
                    let trimmed = entry.trim();
                    if !trimmed.is_empty() {
                        overrides.hide_modules.insert(trimmed.to_string());
                    }
                }
            }
            "--memory-percent" => overrides.set_bool("memory_percent", true),
            "--no-memory-percent" => overrides.set_bool("memory_percent", false),
            "--cpu-show-temp" => overrides.set_bool("cpu_show_temp", true),
            "--no-cpu-show-temp" => overrides.set_bool("cpu_show_temp", false),
            "--cpu-speed" => overrides.set_bool("cpu_speed", true),
            "--no-cpu-speed" => overrides.set_bool("cpu_speed", false),
            "--cpu-frequency" => overrides.set_bool("cpu_frequency", true),
            "--no-cpu-frequency" => overrides.set_bool("cpu_frequency", false),
            "--cpu-cores" => overrides.set_bool("cpu_cores", true),
            "--no-cpu-cores" => overrides.set_bool("cpu_cores", false),
            "--cpu-brand" => overrides.set_bool("cpu_brand", true),
            "--no-cpu-brand" => overrides.set_bool("cpu_brand", false),
            "--shell-path" => overrides.set_bool("shell_path", true),
            "--no-shell-path" => overrides.set_bool("shell_path", false),
            "--shell-version" => overrides.set_bool("shell_version", true),
            "--no-shell-version" => overrides.set_bool("shell_version", false),
            "--refresh-rate" => overrides.set_bool("refresh_rate", true),
            "--no-refresh-rate" => overrides.set_bool("refresh_rate", false),
            "--de-version" => overrides.set_bool("de_version", true),
            "--no-de-version" => overrides.set_bool("de_version", false),
            _ => {
                println!("❌ Unknown argument: {}", arg);
                print_help();
                return Err(1);
            }
        }
    }

    Ok(overrides)
}

/// Flags that consume the following argument as their value.
const VALUE_FLAGS: &[&str] = &[
    "--completions",
    "--theme",
    "--config",
    "--modules",
    "--only",
    "--hide",
    "--ascii_distro",
    "--ascii_colors",
    "--custom_ascii_path",
    "--battery-display",
    "--disk-display",
    "--disk-subtitle",
    "--disk-path",
    "--memory-unit",
    "--packages",
    "--package-managers",
    "--uptime",
    "--os-age",
    "--distro-display",
    "--color-blocks",
    "--cpu-temp-unit",
    "--cache-dir",
];

/// Splits the arguments after `config` into the subcommand and global flags.
///
/// This keeps `infors config show --memory-unit gib` and
/// `infors --memory-unit gib config show` equivalent: flags on either side of
/// the `config` keyword reach the same override set.
fn split_config_args(rest: &[String]) -> (Vec<String>, Vec<String>) {
    let mut sub_args = Vec::new();
    let mut flag_args = Vec::new();
    let mut args = rest.iter();

    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--shell" | "--force" | "-f" | "--help" | "-h" | "help" => {
                sub_args.push(arg.clone());
            }
            _ if arg.starts_with('-') => {
                flag_args.push(arg.clone());
                if VALUE_FLAGS.contains(&arg.as_str())
                    && let Some(value) = args.next()
                {
                    flag_args.push(value.clone());
                }
            }
            _ => sub_args.push(arg.clone()),
        }
    }

    (sub_args, flag_args)
}

/// Splits the arguments after `cache` into the subcommand and global flags.
///
/// `--collector`, `--all` and `--yes` belong to the subcommand; everything else
/// (`--cache-dir`, `--config`, `--no-config`, …) is parsed exactly like a normal
/// flag, on either side of the `cache` keyword.
fn split_cache_args(rest: &[String]) -> (Vec<String>, Vec<String>) {
    let mut sub_args = Vec::new();
    let mut flag_args = Vec::new();
    let mut args = rest.iter();

    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--collector" => {
                sub_args.push(arg.clone());
                if let Some(value) = args.next() {
                    sub_args.push(value.clone());
                }
            }
            "--all" | "--yes" | "-y" | "--help" | "-h" | "help" => sub_args.push(arg.clone()),
            _ if arg.starts_with('-') => {
                flag_args.push(arg.clone());
                if VALUE_FLAGS.contains(&arg.as_str())
                    && let Some(value) = args.next()
                {
                    flag_args.push(value.clone());
                }
            }
            _ => sub_args.push(arg.clone()),
        }
    }

    (sub_args, flag_args)
}

/// Folds flags parsed after the `config` keyword into the main override set.
fn merge_overrides(base: &mut CliOverrides, extra: CliOverrides) {
    base.flags.extend(extra.flags);
    base.hide_modules.extend(extra.hide_modules);
    if extra.only_modules.is_some() {
        base.only_modules = extra.only_modules;
    }
    if extra.config_path.is_some() {
        base.config_path = extra.config_path;
        base.use_defaults = false;
    }
    if extra.use_defaults {
        base.use_defaults = true;
        base.config_path = None;
    }
    if extra.modules.is_some() {
        base.modules = extra.modules;
    }
    if extra.theme.is_some() {
        base.theme = extra.theme;
    }
    base.donut |= extra.donut;
    base.no_theme |= extra.no_theme;
    base.json |= extra.json;
    base.no_cache |= extra.no_cache;
    base.refresh |= extra.refresh;
    base.timing |= extra.timing;
    if extra.cache_dir.is_some() {
        base.cache_dir = extra.cache_dir;
    }
    base.no_color |= extra.no_color;
}

fn expect_value(args: &mut impl Iterator<Item = String>, flag: &str) -> Result<String, i32> {
    if let Some(val) = args.next() {
        Ok(val)
    } else {
        println!("❌ {flag} requires a value");
        println!("⚠️ use --help for more info");
        Err(1)
    }
}

/// Long options offered by the CLI, used to generate shell completions.
const LONG_OPTIONS: &[&str] = &[
    "--version",
    "--help",
    "--list-options",
    "--list-modules",
    "--completions",
    "--init",
    "--reinit",
    "--config",
    "--no-config",
    "--donut",
    "--json",
    "--timing",
    "--no-cache",
    "--refresh",
    "--cache-dir",
    "--no-color",
    "--plain",
    "--theme",
    "--list-themes",
    "--no-theme",
    "--modules",
    "--only",
    "--hide",
    "--ascii_distro",
    "--ascii_colors",
    "--custom_ascii_path",
    "--battery-display",
    "--disk-display",
    "--disk-subtitle",
    "--disk-path",
    "--memory-unit",
    "--packages",
    "--package-managers",
    "--uptime",
    "--os-age",
    "--distro-display",
    "--color-blocks",
    "--cpu-temp-unit",
    "--memory-percent",
    "--no-memory-percent",
    "--cpu-show-temp",
    "--no-cpu-show-temp",
    "--cpu-speed",
    "--no-cpu-speed",
    "--cpu-frequency",
    "--no-cpu-frequency",
    "--cpu-cores",
    "--no-cpu-cores",
    "--cpu-brand",
    "--no-cpu-brand",
    "--shell-path",
    "--no-shell-path",
    "--shell-version",
    "--no-shell-version",
    "--refresh-rate",
    "--no-refresh-rate",
    "--de-version",
    "--no-de-version",
];

/// Words offered by the shell completions.
fn completion_words() -> String {
    let mut words: Vec<&str> = LONG_OPTIONS.to_vec();
    words.push("config");
    words.extend(crate::config::cli::SUBCOMMANDS);
    words.extend(["--shell", "--force"]);
    words.push("cache");
    words.extend(crate::cache::cli::SUBCOMMANDS);
    words.extend(["--collector", "--all", "--yes"]);
    words.join(" ")
}

/// Renders completions for `shell`, or a usage message for unknown shells.
fn completions(shell: &str) -> String {
    let words = completion_words();
    let mut out = String::new();

    match shell.to_ascii_lowercase().as_str() {
        "bash" => {
            out.push_str(&format!(
                "# bash completion for infors\ncomplete -W \"{words}\" infors\n"
            ));
        }
        "zsh" => {
            out.push_str(&format!("#compdef infors\n_arguments '*: :({words})'\n"));
        }
        "fish" => {
            for option in LONG_OPTIONS {
                out.push_str(&format!("complete -c infors -l {}\n", &option[2..]));
            }
            out.push_str("complete -c infors -n \"__fish_use_subcommand\" -a config -d \"Manage config.jsonc\"\n");
            for (name, description) in [
                ("path", "Print the active config path"),
                ("init", "Write the default config if missing"),
                ("check", "Validate the config and report errors"),
                ("edit", "Open the config in $VISUAL/$EDITOR"),
                ("show", "Print the effective merged config"),
                ("schema", "Print the bundled JSON Schema"),
            ] {
                out.push_str(&format!(
                    "complete -c infors -n \"__fish_seen_subcommand_from config\" -a {name} -d \"{description}\"\n"
                ));
            }
            for name in crate::config::cli::SUBCOMMANDS {
                out.push_str(&format!(
                    "complete -c infors -n \"__fish_seen_subcommand_from {name}\" -l config -r -d \"Config file to use\"\n"
                ));
            }
            out.push_str("complete -c infors -n \"__fish_seen_subcommand_from path\" -l shell -d \"Print an export line\"\n");
            out.push_str("complete -c infors -n \"__fish_seen_subcommand_from init\" -l force -s f -d \"Overwrite existing config\"\n");
            out.push_str(
                "complete -c infors -n \"__fish_use_subcommand\" -a cache -d \"Inspect and clear the collector cache\"\n",
            );
            for (name, description) in [
                ("stats", "Per-collector entries, bytes, age, TTL and state"),
                ("clear", "Delete cached entries"),
                ("prune", "Reclaim expired and corrupt entries"),
            ] {
                out.push_str(&format!(
                    "complete -c infors -n \"__fish_seen_subcommand_from cache\" -a {name} -d \"{description}\"\n"
                ));
            }
            for name in crate::cache::cli::SUBCOMMANDS {
                out.push_str(&format!(
                    "complete -c infors -n \"__fish_seen_subcommand_from {name}\" -l cache-dir -r -d \"Cache directory to act on\"\n"
                ));
            }
            out.push_str("complete -c infors -n \"__fish_seen_subcommand_from clear\" -l collector -r -d \"Collector to delete\"\n");
            out.push_str("complete -c infors -n \"__fish_seen_subcommand_from clear\" -l all -d \"Delete every cached entry\"\n");
            out.push_str("complete -c infors -n \"__fish_seen_subcommand_from clear\" -l yes -s y -d \"Delete everything without a target\"\n");
        }
        other => {
            out.push_str(&format!("❌ Unsupported shell: {other}\n"));
            out.push_str("⚠️ Supported shells: bash, zsh, fish\n");
        }
    }

    out
}

#[allow(clippy::print_literal)]
pub fn print_help() {
    println!(
        "{}",
        r#"🧠 infors — Minimal, Stylish System Info for Your Terminal

USAGE:
  infors [OPTIONS]
  infors config <SUBCOMMAND> [OPTIONS]
  infors cache <SUBCOMMAND> [OPTIONS]

SUBCOMMANDS:
  config path              Print the active config path (--shell for an export line)
  config init              Write the default config when missing (--force to overwrite)
  config check             Validate the config, reporting line:column on errors
  config edit              Open the config in $VISUAL / $EDITOR
  config show              Print the effective merged config as JSONC
  config schema            Print the bundled JSON Schema
  cache stats              What is cached: entries, bytes, age, TTL and state
  cache prune              Remove expired, corrupt and older-schema entries
  cache clear              Delete entries (--all, or --collector <name>)

OPTIONS:
  -V, --version            Print version information and exit
  -h, --help               Show this help message and exit
  -i, --init               Create the default config file in ~/.config/infors/
  -r, --reinit             Reinitialize the config file to defaults
  -l, --list-options       Show all available config options and values
      --config <path>      Load configuration from a custom file
      --no-config          Ignore config files and use built-in defaults
      --donut              Spin the ASCII logo as a 3D donut (Ctrl+C to exit)
      --json               Print collected system info as JSON and exit
      --timing             Print per-module wall time to stderr
      --no-cache           Disable the on-disk cache for this run
      --refresh            Ignore cached values and rewrite the cache
      --cache-dir <path>   Override the cache directory
      --no-color, --plain  Disable ANSI colors in the output
      --theme <name>       Use a color theme, bundled or from the themes dir
      --list-themes        List every theme with its source and preview line
      --no-theme           Ignore config/CLI themes and use the built-in default
      --modules <list>     Build the layout from a module list (comma-separated)
      --list-modules       List every module name accepted in the layout
      --completions <sh>   Print shell completions (bash, zsh, fish)

  --ascii_distro <s>       Override detected distro (e.g., ubuntu, arch, arch_small)
  --ascii_colors <s>       Override color palette (e.g., 2,7,3 or "distro")
  --custom_ascii_path <p>  Use ASCII art from the given file path

  --battery-display <mode> Battery output style (off, bar, infobar, barinfo)
  --disk-display <mode>    Disk output style (info, percentage, infobar, barinfo, bar)
  --disk-subtitle <mode>   Disk subtitle (name, dir, none, mount)
  --memory-unit <unit>     Force memory unit (kib, mib, gib)
  --packages <mode>        Package summary verbosity (off, on, tiny)
  --uptime <mode>          Uptime shorthand (full, tiny, seconds)
  --os-age <mode>          OS age shorthand (full, tiny, seconds)
  --distro-display <mode>  Distro detail level (name, name_version, ...)
  --color-blocks <glyph>   Glyph used for color swatches
  --cpu-temp-unit <unit>   CPU temperature unit (C, F, off)
  --only <list>            Render only listed modules (comma-separated)
  --hide <list>            Hide listed modules (comma-separated)

  --memory-percent / --no-memory-percent
  --cpu-show-temp   / --no-cpu-show-temp
  --cpu-speed       / --no-cpu-speed
  --cpu-frequency   / --no-cpu-frequency
  --cpu-cores       / --no-cpu-cores
  --cpu-brand       / --no-cpu-brand
  --shell-path      / --no-shell-path
  --shell-version   / --no-shell-version
  --refresh-rate    / --no-refresh-rate
  --de-version      / --no-de-version

DESCRIPTION:
  infors is a modern, minimal, and the fastest system info tool,
  written in Rust, designed for terminal enthusiasts.

  It fetches and prints system information like:
    • OS, Kernel, Uptime
    • CPU, GPU, Memory, Disks
    • Shell, WM, DE, Theme
    • Resolution, Battery, Current Song

  🛠️  Configuration:
    • Linux:   ~/.config/infors/config.jsonc
    • Windows: %APPDATA%/infors/config.jsonc
    One JSONC file with inline comments covering flags and a Fastfetch-style modules array.
    Edit it to control appearance, spacing (via "break" entries), and output order.

EXAMPLES:
  infors                         🚀 Run normally with your config
  infors --init                  🔧 Create the default config file
  infors --ascii_distro arch     🎨 Use Arch logo manually
  infors --ascii_colors 2,7,3    🌈 Use custom colors
  infors --theme nord            🎨 Apply the Nord color theme
  infors --list-themes           🖌️  Preview every theme and its source
  infors --packages tiny         📦 Compact package summary for screenshots
  infors --only cpu,memory       🧩 Focus on specific modules temporarily
  infors --donut                 🍩 Spin the logo as a 3D donut
  infors --json                  🧾 Machine-readable output for scripts
  infors --timing                ⏱️  Show per-module wall time on stderr
  infors --refresh               🔄 Rebuild the on-disk cache
  infors --modules cpu,memory    🧩 Compose a layout on the fly
  infors cache stats             💽 What is cached, and how big is it?
  infors cache prune             🧹 Reclaim expired and corrupt entries
  infors cache clear --all       🗑️  Delete everything in the cache
  infors --completions bash      🐚 Generate shell completions
  infors --list-options          📜 View all available configuration keys
  infors config path             📍 Where does my config live?
  infors config check            ✅ Does my config parse?
  infors config show             👀 What values actually run?

TIPS:
  • Adjust styles in the `flags` section (e.g., ascii_distro, disk_display, battery_display)
  • Reorder entries in the `modules` array (use "break" for spacing)
  • Tweak `logo.padding` to add margins around the ASCII art

For more, see the README or run `infors --list-options`.
        "#
    );
}

#[allow(clippy::print_literal)]
pub fn list_options() {
    println!(
        "{}",
        r#"

📄 infors Configuration Options Reference
──────────────────────────────────────────────

📁 infors stores everything in a single JSONC file:
  • Linux:   ~/.config/infors/config.jsonc
  • Windows: %APPDATA%/infors/config.jsonc

🗂️  Sections inside config.jsonc:
  • 🖼️ flags — Display and formatting options
  • 💽 cache — Optional on-disk cache for slow collectors
  • 🧱 modules — Output order and custom rows
──────────────────────────────────────────────
🖼️ flags — Display and Formatting Options
──────────────────────────────────────────────
  ascii_distro        = "auto" | <name>
      Which ASCII art to use. "auto" detects your distro or specify a distro name (e.g., "arch").
  
  ascii_colors        = "distro" | <list>
      Color palette for ASCII art. "distro" uses default, or provide a comma-separated list (e.g., "1,2,3,4").
      An explicit list wins over the theme's ASCII slots.
  
  custom_ascii_path   = "" | <path>
      Path to a custom ASCII art file. Empty for default.
  
  battery_display     = "off" | "bar" | "infobar" | "barinfo"
      How to show battery info: none, bar only, info+bar, or bar+info.
  
  color_blocks        = <string>
      String used for color blocks (e.g., "███", "\#\#\#").
  
  cpu_brand           = true | false
      Show CPU brand name.
  
  cpu_cores           = true | false
      Show CPU core count.
  
  cpu_frequency       = true | false
      Show CPU frequency.
  
  cpu_speed           = true | false
      Show CPU speed.
  
  cpu_temp            = "C" | "F"
      Temperature unit for CPU: Celsius or Fahrenheit.
  
  cpu_show_temp       = true | false
      Show CPU temperature.
  
  de_version          = true | false
      Show desktop environment version.
  
  distro_display      = "name" | "name_version" | "name_arch" | "name_model" | "name_model_version" | "name_model_arch" | "name_model_version_arch"
      How much detail to show for OS info.
  
  disk_display        = "info" | "percentage" | "infobar" | "barinfo" | "bar"
      Disk usage display style.
  
  disk_subtitle       = "name" | "dir" | "none" | "mount"
      Disk label: device, last dir, none, or full mount point.

  disk_paths          = [] | [<path>, ...]
      Mount points reported by the disk module. Empty means every real mount.
  
  memory_percent      = true | false
      Show memory as percent.
  
  memory_unit         = "mib" | "gib" | "kib"
      Memory unit.
  
  package_managers    = "off" | "on" | "tiny"
      Package info: none, full, or compact.
  
  refresh_rate        = true | false
      Show display refresh rate.
  
  shell_path          = true | false
      Show full shell path.
  
  shell_version       = true | false
      Show shell version.
  
  uptime_shorthand    = "full" | "tiny" | "seconds"
      Uptime format: verbose, compact, or seconds only.
 
  os_age_shorthand    = "full" | "tiny" | "seconds"
      Format for the OS install age module.

──────────────────────────────────────────────
💽 cache — On-Disk Cache
──────────────────────────────────────────────
  enabled             = true | false
      Cache slow, static collectors. Dynamic data (disk, memory, uptime, song)
      is never cached.

  ttl_seconds.packages = <seconds>   Package counts (default 86400).
  ttl_seconds.theme    = <seconds>   Desktop theme (default 3600).
  ttl_seconds.wm       = <seconds>   Window manager (default 3600).
      Set a collector's TTL to 0 to keep it live.

  dir                 = "" | <path>
      Cache directory. Empty uses the platform cache dir.

  max_bytes           = <bytes>
      Size cap for the whole cache directory (default 1048576). A write that
      would exceed it reclaims expired entries first, then evicts the oldest.
      Set it to 0 to keep the cache from writing anything.
      Inspect with `infors cache stats`, reclaim with `infors cache prune`.

──────────────────────────────────────────────
🖼 logo — ASCII Art Overrides
──────────────────────────────────────────────
  type              = "auto" | "file"
      Select built-in art or load from disk.

  source            = <path>
      Path to a custom ASCII art file (used when type is "file").

  padding.top       = <number>
      Add blank lines above the ASCII logo.

  padding.right     = <number>
      Add spacing between the ASCII logo and information column.

  padding.left      = <number>
      Indent the ASCII logo horizontally.

──────────────────────────────────────────────
🧱 modules — Output Order and Custom Rows
──────────────────────────────────────────────
  Each entry is either:
    • "break" — insert a blank spacer line
    • { "type": <field>, "key": <label>, ... } — render a module
  - type: Matches the collectors listed below under Information Blocks.
  - key: Optional label (set to "" for no label).
  - keyColor: Optional color name (e.g., blue, bright_magenta).
  - format: When type is "custom", print the string verbatim.

Add, remove, or duplicate modules to customize your output. Mix in "break" strings wherever you want spacing.

──────────────────────────────────────────────
✏️  Edit config.jsonc in your favorite text editor. Inline comments explain each option in detail.
        "#
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(items: &[&str]) -> Result<CliOverrides, i32> {
        handle_args(items.iter().map(|item| item.to_string()))
    }

    #[test]
    fn no_arguments_yield_default_overrides() {
        let overrides = parse(&[]).expect("empty argv is valid");
        assert!(overrides.flags.is_empty());
        assert!(!overrides.json && !overrides.donut && !overrides.no_color);
    }

    #[test]
    fn existing_flags_keep_their_meaning() {
        let overrides = parse(&[
            "--memory-unit",
            "gib",
            "--only",
            "cpu, memory",
            "--hide",
            "song",
            "--json",
            "--no-color",
        ])
        .expect("valid flags");

        assert_eq!(
            overrides.flags.get("memory_unit").map(String::as_str),
            Some("gib")
        );
        assert_eq!(
            overrides.only_modules.as_deref(),
            Some(&["cpu".to_string(), "memory".to_string()][..])
        );
        assert!(overrides.hide_modules.contains("song"));
        assert!(overrides.json);
        assert!(overrides.no_color);
    }

    #[test]
    fn boolean_toggles_still_pair_up() {
        let overrides = parse(&["--no-cpu-brand", "--shell-path"]).expect("valid flags");
        assert_eq!(
            overrides.flags.get("cpu_brand").map(String::as_str),
            Some("false")
        );
        assert_eq!(
            overrides.flags.get("shell_path").map(String::as_str),
            Some("true")
        );
    }

    #[test]
    fn split_keeps_global_flags_out_of_the_subcommand() {
        let rest: Vec<String> = ["show", "--memory-unit", "gib", "--only", "cpu"]
            .iter()
            .map(|item| item.to_string())
            .collect();
        let (sub_args, flag_args) = split_config_args(&rest);

        assert_eq!(sub_args, vec!["show".to_string()]);
        assert_eq!(
            flag_args,
            vec![
                "--memory-unit".to_string(),
                "gib".to_string(),
                "--only".to_string(),
                "cpu".to_string()
            ]
        );
    }

    #[test]
    fn split_keeps_subcommand_only_flags_in_place() {
        let rest: Vec<String> = ["init", "--force", "--no-config"]
            .iter()
            .map(|item| item.to_string())
            .collect();
        let (sub_args, flag_args) = split_config_args(&rest);
        assert_eq!(sub_args, vec!["init".to_string(), "--force".to_string()]);
        assert_eq!(flag_args, vec!["--no-config".to_string()]);
    }

    #[test]
    fn config_subcommands_do_not_swallow_trailing_flags() {
        let overrides = parse(&[
            "config",
            "show",
            "--no-config",
            "--memory-unit",
            "gib",
            "--only",
            "cpu,memory",
        ]);
        assert_eq!(overrides.err(), Some(0));
    }

    #[test]
    fn theme_flags_after_config_still_reach_the_command() {
        assert_eq!(
            parse(&["config", "show", "--no-config", "--theme", "nord"]).err(),
            Some(0)
        );
        assert_eq!(
            parse(&["--theme", "nord", "config", "show", "--no-config"]).err(),
            Some(0)
        );
    }

    #[test]
    fn config_errors_keep_the_exit_code_of_usage_problems() {
        assert_eq!(parse(&["config"]).err(), Some(0));
        assert_eq!(parse(&["config", "nope"]).err(), Some(1));
        assert_eq!(parse(&["config", "show", "--bogus"]).err(), Some(1));
    }

    #[test]
    fn split_keeps_cache_subcommand_flags_separate() {
        let rest: Vec<String> = ["clear", "--collector", "theme", "--cache-dir", "/tmp/c"]
            .iter()
            .map(|item| item.to_string())
            .collect();
        let (sub_args, flag_args) = split_cache_args(&rest);

        assert_eq!(
            sub_args,
            vec![
                "clear".to_string(),
                "--collector".to_string(),
                "theme".to_string()
            ]
        );
        assert_eq!(
            flag_args,
            vec!["--cache-dir".to_string(), "/tmp/c".to_string()]
        );
    }

    #[test]
    fn cache_subcommands_dispatch_hermetically() {
        let dir = crate::test_utils::TempDir::new("cache-dispatch");
        let marker = dir.write("cache/.keep", "");
        let path = marker
            .parent()
            .expect("cache dir")
            .to_str()
            .expect("utf-8 path")
            .to_string();

        assert_eq!(
            parse(&[
                "cache",
                "stats",
                "--no-config",
                "--cache-dir",
                path.as_str()
            ])
            .err(),
            Some(0)
        );
        assert_eq!(parse(&["cache"]).err(), Some(0));
        assert_eq!(parse(&["cache", "nope"]).err(), Some(1));
        assert_eq!(parse(&["cache", "clear", "--bogus"]).err(), Some(1));
    }

    #[test]
    fn completions_mention_the_config_subcommands() {
        let bash = completions("bash");
        for word in ["config", "path", "check", "show", "schema"] {
            assert!(bash.contains(word), "bash completion missing {word}");
        }
        let fish = completions("fish");
        assert!(fish.contains("__fish_seen_subcommand_from config"));
        assert!(fish.contains("-l shell"));
        assert!(completions("tcsh").contains("Unsupported shell"));

        for word in ["cache", "stats", "clear", "prune", "--collector"] {
            assert!(bash.contains(word), "bash completion missing {word}");
        }
        assert!(fish.contains("__fish_use_subcommand\" -a cache"));
    }
}
