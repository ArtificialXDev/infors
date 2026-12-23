//! The single description of the CLI surface.
//!
//! [`OPTIONS`] is the flag table: `--help` renders its option block from it and
//! every completion script reads it, so a flag can never reach one and miss the
//! other. The parser in [`crate::modules::helper`] stays hand-rolled, and a test
//! keeps its accepted spellings in step with this table.

pub mod completions;

/// Where a flag lives on the command line.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Surface {
    /// A flag of the `infors` command itself.
    Root,
    /// An option that only applies under `infors config`.
    Config,
    /// An option that only applies under `infors cache`.
    Cache,
}

/// One flag accepted by the parser.
#[derive(Debug)]
pub struct CliOption {
    /// Primary long spelling, e.g. `--no-color`.
    pub long: &'static str,
    /// Further long spellings, shown beside the primary one and offered by
    /// every completion script.
    pub aliases: &'static [&'static str],
    /// Short spelling without the dash, e.g. `V` for `-V`.
    pub short: Option<&'static str>,
    /// Value placeholder in `--help`, e.g. `<path>`.
    pub value: Option<&'static str>,
    /// One-line description; empty for `--x` / `--no-x` rows.
    pub summary: &'static str,
    /// True for the `--x` half of a boolean toggle pair.
    pub toggle: bool,
    /// Whether the flag belongs to the root command or to `config`.
    pub surface: Surface,
    /// Flags hidden from `--help` but still offered by the completions.
    pub hidden: bool,
}

const fn opt(long: &'static str, summary: &'static str) -> CliOption {
    CliOption {
        long,
        aliases: &[],
        short: None,
        value: None,
        summary,
        toggle: false,
        surface: Surface::Root,
        hidden: false,
    }
}

const fn valued(long: &'static str, value: &'static str, summary: &'static str) -> CliOption {
    CliOption {
        value: Some(value),
        ..opt(long, summary)
    }
}

const fn toggled(long: &'static str) -> CliOption {
    CliOption {
        toggle: true,
        ..opt(long, "")
    }
}

const fn with_short(mut option: CliOption, short: &'static str) -> CliOption {
    option.short = Some(short);
    option
}

const fn with_aliases(mut option: CliOption, aliases: &'static [&'static str]) -> CliOption {
    option.aliases = aliases;
    option
}

const fn hidden(mut option: CliOption) -> CliOption {
    option.hidden = true;
    option
}

const fn config_option(mut option: CliOption) -> CliOption {
    option.surface = Surface::Config;
    option.hidden = true;
    option
}

const fn cache_option(mut option: CliOption) -> CliOption {
    option.surface = Surface::Cache;
    option.hidden = true;
    option
}

/// Every flag the parser accepts.
///
/// The declaration order is the order the flat bash/zsh word lists and the fish
/// `complete` lines use, so these entries must be added in place rather than
/// appended to the end. `--help` uses [`HELP_GROUPS`] for its own layout.
pub const OPTIONS: &[CliOption] = &[
    with_short(opt("--version", "Print version information and exit"), "V"),
    with_short(opt("--help", "Show this help message and exit"), "h"),
    with_short(
        opt(
            "--list-options",
            "Show all available config options and values",
        ),
        "l",
    ),
    opt(
        "--list-modules",
        "List every module name accepted in the layout",
    ),
    valued(
        "--completions",
        "<sh>",
        "Print shell completions (bash, zsh, fish, powershell, nushell, elvish)",
    ),
    with_short(
        opt(
            "--init",
            "Create the default config file in ~/.config/infors/",
        ),
        "i",
    ),
    with_short(
        opt("--reinit", "Reinitialize the config file to defaults"),
        "r",
    ),
    valued(
        "--config",
        "<path>",
        "Load configuration from a custom file",
    ),
    opt(
        "--no-config",
        "Ignore config files and use built-in defaults",
    ),
    opt(
        "--donut",
        "Spin the ASCII logo as a 3D donut (Ctrl+C to exit)",
    ),
    opt("--json", "Print collected system info as JSON and exit"),
    opt("--timing", "Print per-module wall time to stderr"),
    opt("--no-cache", "Disable the on-disk cache for this run"),
    opt("--refresh", "Ignore cached values and rewrite the cache"),
    valued("--cache-dir", "<path>", "Override the cache directory"),
    cache_option(valued(
        "--collector",
        "<name>",
        "Delete this collector's entry (repeatable)",
    )),
    cache_option(opt("--all", "Delete every cached entry")),
    with_short(
        cache_option(opt("--yes", "Delete everything without a target")),
        "y",
    ),
    with_aliases(
        opt("--no-color", "Disable ANSI colors in the output"),
        &["--plain"],
    ),
    valued(
        "--theme",
        "<name>",
        "Use a color theme, bundled or from the themes dir",
    ),
    opt(
        "--list-themes",
        "List every theme with its source and preview line",
    ),
    opt(
        "--no-theme",
        "Ignore config/CLI themes and use the built-in default",
    ),
    valued(
        "--modules",
        "<list>",
        "Build the layout from a module list (comma-separated)",
    ),
    valued(
        "--only",
        "<list>",
        "Render only listed modules (comma-separated)",
    ),
    valued("--hide", "<list>", "Hide listed modules (comma-separated)"),
    valued(
        "--ascii_distro",
        "<s>",
        "Override detected distro (e.g., ubuntu, arch, arch_small)",
    ),
    valued(
        "--ascii_colors",
        "<s>",
        "Override color palette (e.g., 2,7,3 or \"distro\")",
    ),
    valued(
        "--custom_ascii_path",
        "<p>",
        "Use ASCII art from the given file path",
    ),
    valued(
        "--battery-display",
        "<mode>",
        "Battery output style (off, bar, infobar, barinfo)",
    ),
    valued(
        "--disk-display",
        "<mode>",
        "Disk output style (info, percentage, infobar, barinfo, bar)",
    ),
    valued(
        "--disk-subtitle",
        "<mode>",
        "Disk subtitle (name, dir, none, mount)",
    ),
    valued(
        "--disk-path",
        "<list>",
        "Limit the disk module to specific mount points",
    ),
    valued(
        "--memory-unit",
        "<unit>",
        "Force memory unit (kib, mib, gib)",
    ),
    valued(
        "--packages",
        "<mode>",
        "Package summary verbosity (off, on, tiny)",
    ),
    hidden(valued(
        "--package-managers",
        "<mode>",
        "Package summary verbosity (off, on, tiny)",
    )),
    valued(
        "--uptime",
        "<mode>",
        "Uptime shorthand (full, tiny, seconds)",
    ),
    valued(
        "--os-age",
        "<mode>",
        "OS age shorthand (full, tiny, seconds)",
    ),
    valued(
        "--distro-display",
        "<mode>",
        "Distro detail level (name, name_version, ...)",
    ),
    valued("--color-blocks", "<glyph>", "Glyph used for color swatches"),
    valued(
        "--cpu-temp-unit",
        "<unit>",
        "CPU temperature unit (C, F, off)",
    ),
    toggled("--memory-percent"),
    toggled("--cpu-show-temp"),
    toggled("--cpu-speed"),
    toggled("--cpu-frequency"),
    toggled("--cpu-cores"),
    toggled("--cpu-brand"),
    toggled("--shell-path"),
    toggled("--shell-version"),
    toggled("--refresh-rate"),
    toggled("--de-version"),
    config_option(opt("--shell", "Print an export line")),
    config_option(with_short(opt("--force", "Overwrite existing config"), "f")),
];

/// One row of the `--help` option block.
pub enum HelpRow {
    /// A documented flag, rendered from its table entry.
    Flag(&'static str),
    /// A `--x / --no-x` pair with the column its slash has always sat in.
    Pair(&'static str, usize),
}

/// A block of `--help` option rows, separated from its neighbours by a blank line.
pub struct HelpGroup {
    pub rows: &'static [HelpRow],
    /// Whether rows without a short form reserve the `-x, ` column.
    pub reserve_short: bool,
}

/// `--help` layout.
///
/// Every visible entry of [`OPTIONS`] appears here exactly once; toggles use
/// [`HelpRow::Pair`] because the shipped help aligns their slashes by hand.
pub const HELP_GROUPS: &[HelpGroup] = &[
    HelpGroup {
        reserve_short: true,
        rows: &[
            HelpRow::Flag("--version"),
            HelpRow::Flag("--help"),
            HelpRow::Flag("--init"),
            HelpRow::Flag("--reinit"),
            HelpRow::Flag("--list-options"),
            HelpRow::Flag("--config"),
            HelpRow::Flag("--no-config"),
            HelpRow::Flag("--donut"),
            HelpRow::Flag("--json"),
            HelpRow::Flag("--timing"),
            HelpRow::Flag("--no-cache"),
            HelpRow::Flag("--refresh"),
            HelpRow::Flag("--cache-dir"),
            HelpRow::Flag("--no-color"),
            HelpRow::Flag("--theme"),
            HelpRow::Flag("--list-themes"),
            HelpRow::Flag("--no-theme"),
            HelpRow::Flag("--modules"),
            HelpRow::Flag("--list-modules"),
            HelpRow::Flag("--completions"),
        ],
    },
    HelpGroup {
        reserve_short: false,
        rows: &[
            HelpRow::Flag("--ascii_distro"),
            HelpRow::Flag("--ascii_colors"),
            HelpRow::Flag("--custom_ascii_path"),
        ],
    },
    HelpGroup {
        reserve_short: false,
        rows: &[
            HelpRow::Flag("--battery-display"),
            HelpRow::Flag("--disk-display"),
            HelpRow::Flag("--disk-subtitle"),
            HelpRow::Flag("--disk-path"),
            HelpRow::Flag("--memory-unit"),
            HelpRow::Flag("--packages"),
            HelpRow::Flag("--uptime"),
            HelpRow::Flag("--os-age"),
            HelpRow::Flag("--distro-display"),
            HelpRow::Flag("--color-blocks"),
            HelpRow::Flag("--cpu-temp-unit"),
            HelpRow::Flag("--only"),
            HelpRow::Flag("--hide"),
        ],
    },
    HelpGroup {
        reserve_short: false,
        rows: &[
            HelpRow::Pair("--memory-percent", 19),
            HelpRow::Pair("--cpu-show-temp", 20),
            HelpRow::Pair("--cpu-speed", 20),
            HelpRow::Pair("--cpu-frequency", 20),
            HelpRow::Pair("--cpu-cores", 20),
            HelpRow::Pair("--cpu-brand", 20),
            HelpRow::Pair("--shell-path", 20),
            HelpRow::Pair("--shell-version", 20),
            HelpRow::Pair("--refresh-rate", 20),
            HelpRow::Pair("--de-version", 20),
        ],
    },
];

/// Width of the left column of the `--help` option block.
const HELP_COLUMN: usize = 25;

/// Every long spelling of this option, the `--no-x` toggle half included.
pub fn names(option: &'static CliOption) -> Vec<String> {
    let mut names: Vec<String> = std::iter::once(option.long.to_string())
        .chain(option.aliases.iter().map(|alias| alias.to_string()))
        .collect();
    if option.toggle {
        names.push(format!("--no-{}", &option.long[2..]));
    }
    names
}

/// The long names of every option on one [`Surface`], in table order.
pub fn surface_names(surface: Surface) -> Vec<String> {
    OPTIONS
        .iter()
        .filter(|option| option.surface == surface)
        .flat_map(names)
        .collect()
}

/// Every long name the parser accepts, aliases and toggle halves included.
#[cfg(test)]
pub fn all_flag_names() -> Vec<String> {
    OPTIONS.iter().flat_map(names).collect()
}

/// Renders the `OPTIONS:` block of `--help`, one line per row.
pub fn render_options() -> String {
    let mut out = String::new();

    for (group_index, group) in HELP_GROUPS.iter().enumerate() {
        if group_index > 0 {
            out.push('\n');
        }

        for row in group.rows {
            out.push_str(&render_row(row, group.reserve_short));
        }
    }

    out
}

fn render_row(row: &HelpRow, reserve_short: bool) -> String {
    match *row {
        HelpRow::Pair(name, slash) => {
            let base = lookup(name)
                .unwrap_or_else(|| panic!("{name} is listed in HELP_GROUPS but not in OPTIONS"))
                .long;
            let pad = slash.saturating_sub(2 + base.chars().count()).max(1);
            let partner = format!("--no-{}", &base[2..]);
            format!("  {base}{}/ {partner}\n", " ".repeat(pad))
        }
        HelpRow::Flag(name) => {
            let option = lookup(name)
                .unwrap_or_else(|| panic!("{name} is listed in HELP_GROUPS but not in OPTIONS"));
            let mut spec = match option.short {
                Some(short) => format!("-{short}, "),
                None if reserve_short => String::from("    "),
                None => String::new(),
            };
            spec.push_str(option.long);
            if let Some(value) = option.value {
                spec.push(' ');
                spec.push_str(value);
            }
            for alias in option.aliases {
                spec.push_str(", ");
                spec.push_str(alias);
            }

            if option.summary.is_empty() {
                format!("  {spec}\n")
            } else if spec.chars().count() < HELP_COLUMN {
                format!("  {spec:<HELP_COLUMN$}{}\n", option.summary)
            } else {
                format!("  {spec} {}\n", option.summary)
            }
        }
    }
}

/// Looks up an option by any long spelling, including the `--no-x` half.
pub fn lookup(name: &str) -> Option<&'static CliOption> {
    OPTIONS.iter().find(|option| {
        option.long == name
            || option.aliases.contains(&name)
            || (option.toggle && name == format!("--no-{}", &option.long[2..]))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_visible_option_has_exactly_one_help_row() {
        let mut listed: Vec<&str> = HELP_GROUPS
            .iter()
            .flat_map(|group| group.rows.iter())
            .map(|row| match *row {
                HelpRow::Flag(name) | HelpRow::Pair(name, _) => name,
            })
            .collect();
        let mut visible: Vec<&str> = OPTIONS
            .iter()
            .filter(|option| !option.hidden)
            .map(|option| option.long)
            .collect();

        listed.sort_unstable();
        visible.sort_unstable();
        assert_eq!(
            listed, visible,
            "HELP_GROUPS must cover every visible flag exactly once"
        );

        for option in OPTIONS {
            if matches!(option.surface, Surface::Config | Surface::Cache) {
                assert!(
                    option.hidden,
                    "{} belongs to a subcommand and must stay out of the root --help",
                    option.long
                );
            }
        }
    }

    #[test]
    fn flag_names_are_unique() {
        let mut names = all_flag_names();
        let total = names.len();
        names.sort();
        names.dedup();
        assert_eq!(names.len(), total, "two options spell the same flag");
    }

    #[test]
    fn the_help_option_block_matches_the_shipped_text() {
        let golden = include_str!("golden/options.txt").replace("\r\n", "\n");
        assert_eq!(
            render_options(),
            golden,
            "the --help option block drifted from its golden file"
        );
    }

    #[test]
    fn lookup_resolves_aliases_and_toggle_halves() {
        assert_eq!(
            lookup("--plain").map(|option| option.long),
            Some("--no-color")
        );
        assert_eq!(
            lookup("--no-memory-percent").map(|option| option.long),
            Some("--memory-percent")
        );
        assert!(lookup("--nope").is_none());
    }

    /// Long-flag spellings mentioned in Rust source, comments and help prose included.
    fn flag_tokens(source: &str) -> Vec<String> {
        let bytes: Vec<char> = source.chars().collect();
        let mut tokens = Vec::new();
        let mut index = 0;
        while index + 1 < bytes.len() {
            let starts_flag = bytes[index] == '-'
                && bytes[index + 1] == '-'
                && (index == 0
                    || !(bytes[index - 1].is_alphanumeric()
                        || bytes[index - 1] == '-'
                        || bytes[index - 1] == '_'));
            if !starts_flag {
                index += 1;
                continue;
            }
            let mut end = index + 2;
            while end < bytes.len()
                && (bytes[end].is_ascii_alphanumeric() || bytes[end] == '-' || bytes[end] == '_')
            {
                end += 1;
            }
            let token: String = bytes[index..end].iter().collect();
            if token.len() > 2 {
                tokens.push(token);
            }
            index = end;
        }
        tokens.sort();
        tokens.dedup();
        tokens
    }

    #[test]
    fn the_parser_and_the_flag_table_stay_in_step() {
        let parser = include_str!("../modules/helper.rs");
        let parser = parser.split("#[cfg(test)]").next().expect("parser section");
        let parsed = flag_tokens(parser);
        let table = all_flag_names();

        for token in &parsed {
            assert!(
                table.contains(token),
                "`{token}` is handled by the parser but missing from cli::OPTIONS"
            );
        }

        for option in OPTIONS
            .iter()
            .filter(|option| option.surface == Surface::Root)
        {
            for name in names(option) {
                assert!(
                    parsed.contains(&name),
                    "`{name}` is in cli::OPTIONS but the parser never mentions it"
                );
            }
        }
    }

    #[test]
    fn cache_options_are_handled_by_the_cache_command() {
        let cache_cli = include_str!("../cache/cli.rs");
        let parsed = flag_tokens(cache_cli);
        for name in surface_names(Surface::Cache) {
            assert!(
                parsed.contains(&name),
                "`{name}` is offered for `infors cache` but never parsed there"
            );
        }
    }

    #[test]
    fn config_options_are_handled_by_the_config_command() {
        let config_cli = include_str!("../config/cli.rs");
        let parsed = flag_tokens(config_cli);
        for name in surface_names(Surface::Config) {
            assert!(
                parsed.contains(&name),
                "`{name}` is offered for `infors config` but never parsed there"
            );
        }
    }

    #[test]
    fn surface_lists_split_root_and_config_flags() {
        let root = surface_names(Surface::Root);
        assert!(root.contains(&"--json".to_string()));
        assert!(!root.contains(&"--force".to_string()));

        let config = surface_names(Surface::Config);
        assert_eq!(config, vec!["--shell", "--force"]);

        let cache = surface_names(Surface::Cache);
        assert_eq!(cache, vec!["--collector", "--all", "--yes"]);
    }
}
