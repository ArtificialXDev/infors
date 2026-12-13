//! Named color themes bundled with the binary.
//!
//! A theme is a [`Palette`]: one ANSI code per semantic role (title, label,
//! value, accent, key, separator, error, warn) plus the color slots used by
//! the built-in ASCII art. Themes are resolved once at startup and applied on
//! top of the palette produced by `ascii_colors`, so layouts that reference
//! `${label}` / `${value}` follow the theme while explicit `ascii_colors`
//! values keep controlling the logo.
//!
//! The `default` theme carries no palette, which keeps the pre-theme output
//! byte-for-byte identical for anyone who never sets a theme.

use std::collections::HashMap;

use super::utils::{DEFAULT_ANSI_ALL_COLORS, color_palette};

/// Name of the built-in theme that reproduces the historical output.
pub const DEFAULT_THEME_NAME: &str = "default";

/// ANSI codes for the semantic roles a theme controls.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Palette {
    /// Heading color, used for the user@host title line.
    pub title: &'static str,
    /// Module label color (the `OS`, `Kernel`, ... text and labels).
    pub label: &'static str,
    /// Value color. Includes a leading reset so it also clears prior styles.
    pub value: &'static str,
    /// Highlight color for small accents such as the `@` in the title line.
    pub accent: &'static str,
    /// Alias role for labels in custom layouts (`${key}`).
    pub key: &'static str,
    /// Muted color for separators and box-drawing glyphs (`${separator}`).
    pub separator: &'static str,
    /// Color for error text.
    pub error: &'static str,
    /// Color for warnings.
    pub warn: &'static str,
    /// Eight color slots used by the built-in ASCII art (`c1`..`c8`).
    pub ascii: [&'static str; 8],
}

/// A bundled theme: a name, a one-line description, and its palette.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Theme {
    pub name: &'static str,
    pub description: &'static str,
    /// `None` for the `default` theme, which inherits the distro palette.
    pub palette: Option<Palette>,
}

/// Every bundled theme, in `--list-themes` order. `default` comes first.
pub static THEMES: &[Theme] = &[
    Theme {
        name: DEFAULT_THEME_NAME,
        description: "terminal default palette (distro-tinted ASCII art)",
        palette: None,
    },
    Theme {
        name: "catppuccin-mocha",
        description: "Catppuccin Mocha: soft pastels on deep navy",
        palette: Some(Palette {
            title: "\x1b[1;38;5;147m",
            label: "\x1b[38;5;183m",
            value: "\x1b[0;38;5;189m",
            accent: "\x1b[38;5;216m",
            key: "\x1b[38;5;183m",
            separator: "\x1b[38;5;243m",
            error: "\x1b[38;5;211m",
            warn: "\x1b[38;5;223m",
            ascii: [
                "\x1b[38;5;183m",
                "\x1b[38;5;111m",
                "\x1b[38;5;147m",
                "\x1b[38;5;117m",
                "\x1b[38;5;151m",
                "\x1b[38;5;216m",
                "\x1b[38;5;211m",
                "\x1b[38;5;218m",
            ],
        }),
    },
    Theme {
        name: "catppuccin-latte",
        description: "Catppuccin Latte: soft pastels on warm cream",
        palette: Some(Palette {
            title: "\x1b[1;38;5;69m",
            label: "\x1b[38;5;99m",
            value: "\x1b[0;38;5;240m",
            accent: "\x1b[38;5;202m",
            key: "\x1b[38;5;99m",
            separator: "\x1b[38;5;248m",
            error: "\x1b[38;5;161m",
            warn: "\x1b[38;5;172m",
            ascii: [
                "\x1b[38;5;99m",
                "\x1b[38;5;27m",
                "\x1b[38;5;69m",
                "\x1b[38;5;37m",
                "\x1b[38;5;70m",
                "\x1b[38;5;202m",
                "\x1b[38;5;161m",
                "\x1b[38;5;176m",
            ],
        }),
    },
    Theme {
        name: "gruvbox-dark",
        description: "Gruvbox Dark: warm retro earth tones",
        palette: Some(Palette {
            title: "\x1b[1;38;5;208m",
            label: "\x1b[38;5;214m",
            value: "\x1b[0;38;5;187m",
            accent: "\x1b[38;5;108m",
            key: "\x1b[38;5;214m",
            separator: "\x1b[38;5;244m",
            error: "\x1b[38;5;203m",
            warn: "\x1b[38;5;214m",
            ascii: [
                "\x1b[38;5;208m",
                "\x1b[38;5;108m",
                "\x1b[38;5;142m",
                "\x1b[38;5;214m",
                "\x1b[38;5;174m",
                "\x1b[38;5;203m",
                "\x1b[38;5;187m",
                "\x1b[38;5;244m",
            ],
        }),
    },
    Theme {
        name: "nord",
        description: "Nord: cool arctic blues",
        palette: Some(Palette {
            title: "\x1b[1;38;5;110m",
            label: "\x1b[38;5;109m",
            value: "\x1b[0;38;5;254m",
            accent: "\x1b[38;5;139m",
            key: "\x1b[38;5;109m",
            separator: "\x1b[38;5;240m",
            error: "\x1b[38;5;131m",
            warn: "\x1b[38;5;186m",
            ascii: [
                "\x1b[38;5;109m",
                "\x1b[38;5;110m",
                "\x1b[38;5;144m",
                "\x1b[38;5;186m",
                "\x1b[38;5;139m",
                "\x1b[38;5;131m",
                "\x1b[38;5;254m",
                "\x1b[38;5;240m",
            ],
        }),
    },
    Theme {
        name: "tokyo-night",
        description: "Tokyo Night: neon dusk over the city",
        palette: Some(Palette {
            title: "\x1b[1;38;5;117m",
            label: "\x1b[38;5;111m",
            value: "\x1b[0;38;5;153m",
            accent: "\x1b[38;5;141m",
            key: "\x1b[38;5;111m",
            separator: "\x1b[38;5;60m",
            error: "\x1b[38;5;210m",
            warn: "\x1b[38;5;179m",
            ascii: [
                "\x1b[38;5;111m",
                "\x1b[38;5;117m",
                "\x1b[38;5;141m",
                "\x1b[38;5;149m",
                "\x1b[38;5;179m",
                "\x1b[38;5;210m",
                "\x1b[38;5;153m",
                "\x1b[38;5;60m",
            ],
        }),
    },
    Theme {
        name: "dracula",
        description: "Dracula: vivid purple and pink",
        palette: Some(Palette {
            title: "\x1b[1;38;5;212m",
            label: "\x1b[38;5;141m",
            value: "\x1b[0;38;5;255m",
            accent: "\x1b[38;5;117m",
            key: "\x1b[38;5;141m",
            separator: "\x1b[38;5;61m",
            error: "\x1b[38;5;203m",
            warn: "\x1b[38;5;228m",
            ascii: [
                "\x1b[38;5;141m",
                "\x1b[38;5;117m",
                "\x1b[38;5;212m",
                "\x1b[38;5;84m",
                "\x1b[38;5;228m",
                "\x1b[38;5;203m",
                "\x1b[38;5;215m",
                "\x1b[38;5;255m",
            ],
        }),
    },
    Theme {
        name: "solarized-dark",
        description: "Solarized Dark: precision-engineered contrast",
        palette: Some(Palette {
            title: "\x1b[1;38;5;32m",
            label: "\x1b[38;5;36m",
            value: "\x1b[0;38;5;245m",
            accent: "\x1b[38;5;62m",
            key: "\x1b[38;5;36m",
            separator: "\x1b[38;5;240m",
            error: "\x1b[38;5;166m",
            warn: "\x1b[38;5;136m",
            ascii: [
                "\x1b[38;5;32m",
                "\x1b[38;5;36m",
                "\x1b[38;5;62m",
                "\x1b[38;5;100m",
                "\x1b[38;5;136m",
                "\x1b[38;5;166m",
                "\x1b[38;5;245m",
                "\x1b[38;5;168m",
            ],
        }),
    },
    Theme {
        name: "monochrome",
        description: "Monochrome: grayscale for any terminal",
        palette: Some(Palette {
            title: "\x1b[1;38;5;255m",
            label: "\x1b[38;5;252m",
            value: "\x1b[0;38;5;250m",
            accent: "\x1b[38;5;255m",
            key: "\x1b[38;5;252m",
            separator: "\x1b[38;5;241m",
            error: "\x1b[38;5;252m",
            warn: "\x1b[38;5;255m",
            ascii: [
                "\x1b[38;5;252m",
                "\x1b[38;5;255m",
                "\x1b[38;5;245m",
                "\x1b[38;5;241m",
                "\x1b[38;5;235m",
                "\x1b[38;5;250m",
                "\x1b[38;5;255m",
                "\x1b[38;5;238m",
            ],
        }),
    },
];

/// Returns every bundled theme name in display order.
pub fn names() -> Vec<&'static str> {
    THEMES.iter().map(|theme| theme.name).collect()
}

/// Looks up a bundled theme by name. Names are matched case-insensitively
/// and surrounding whitespace is ignored.
pub fn lookup(name: &str) -> Option<&'static Theme> {
    let needle = name.trim();
    THEMES
        .iter()
        .find(|theme| theme.name.eq_ignore_ascii_case(needle))
}

/// Finds the closest bundled theme name, for "did you mean" hints.
///
/// Matching is case-insensitive and ignores `-`/`_`, so `gruvboxdark` still
/// suggests `gruvbox-dark`. Names farther than a third of their length away
/// (minimum two edits) are not suggested.
pub fn suggest(name: &str) -> Option<&'static str> {
    let needle = normalize(name);
    if needle.is_empty() {
        return None;
    }

    let mut best: Option<(usize, &'static str)> = None;
    for theme in THEMES {
        let distance = levenshtein(&needle, &normalize(theme.name));
        if distance < best.map(|(d, _)| d).unwrap_or(usize::MAX) {
            best = Some((distance, theme.name));
        }
    }

    best.filter(|(distance, candidate)| {
        let len = normalize(candidate).len();
        *distance <= 2 || *distance * 3 <= len
    })
    .map(|(_, name)| name)
}

/// Builds the error shown for an unknown `--theme` value.
pub fn unknown_theme_message(name: &str) -> String {
    let mut message = format!("Unknown theme: \"{name}\"");
    if let Some(candidate) = suggest(name) {
        message.push_str(&format!("\nDid you mean \"{candidate}\"?"));
    }
    message.push_str(&format!("\nValid themes: {}", names().join(", ")));
    message.push_str("\nRun `infors --list-themes` to preview them.");
    message
}

/// Outcome of resolving the theme from config and CLI.
#[derive(Debug)]
pub struct ResolvedTheme {
    pub theme: &'static Theme,
    /// Set when the config named a theme that does not exist.
    pub warning: Option<String>,
}

/// Resolves the active theme.
///
/// Precedence, highest first: `--no-theme`, `--theme`, the config `theme` key,
/// then the built-in default. Unknown CLI values are an error; unknown config
/// values fall back to the default with a warning instead of failing.
pub fn resolve(
    cli: Option<&str>,
    config: Option<&str>,
    no_theme: bool,
) -> Result<ResolvedTheme, String> {
    let builtin = lookup(DEFAULT_THEME_NAME).expect("bundled default theme must exist");

    if no_theme {
        return Ok(ResolvedTheme {
            theme: builtin,
            warning: None,
        });
    }

    if let Some(name) = cli {
        let theme = lookup(name).ok_or_else(|| unknown_theme_message(name))?;
        return Ok(ResolvedTheme {
            theme,
            warning: None,
        });
    }

    if let Some(name) = config.map(str::trim).filter(|value| !value.is_empty()) {
        return Ok(match lookup(name) {
            Some(theme) => ResolvedTheme {
                theme,
                warning: None,
            },
            None => ResolvedTheme {
                theme: builtin,
                warning: Some(format!(
                    "Config: theme: unknown value \"{name}\"{} (using \"{DEFAULT_THEME_NAME}\")",
                    suggest(name)
                        .map(|candidate| format!(", did you mean \"{candidate}\"?"))
                        .unwrap_or_default()
                )),
            },
        });
    }

    Ok(ResolvedTheme {
        theme: builtin,
        warning: None,
    })
}

/// Adds the semantic role keys to a palette.
///
/// Without a theme the roles alias the historical codes: labels use `c1` and
/// values use a plain reset, so `${label}OS ${value}Linux` colorizes to exactly
/// the same bytes as `${c1}OS ${reset}Linux`.
pub fn with_roles(palette: &mut HashMap<&'static str, &'static str>) {
    let label = palette.get("c1").copied().unwrap_or("\x1b[1;36m");
    palette.entry("label").or_insert(label);
    palette.entry("title").or_insert(label);
    palette.entry("accent").or_insert(label);
    palette.entry("key").or_insert(label);
    palette.entry("value").or_insert("\x1b[0m");
    palette.entry("separator").or_insert("\x1b[0m");
    palette.entry("error").or_insert("\x1b[1;31m");
    palette.entry("warn").or_insert("\x1b[1;33m");
}

/// Overrides the role keys with a theme's palette.
///
/// The `default` theme has no palette and leaves the map untouched, which is
/// what keeps the output of existing setups identical.
pub fn apply(palette: &mut HashMap<&'static str, &'static str>, theme: &Theme) {
    if let Some(p) = theme.palette {
        palette.insert("title", p.title);
        palette.insert("label", p.label);
        palette.insert("value", p.value);
        palette.insert("accent", p.accent);
        palette.insert("key", p.key);
        palette.insert("separator", p.separator);
        palette.insert("error", p.error);
        palette.insert("warn", p.warn);
    }
}

/// Builds the color map used for the ASCII art when a theme supplies one.
///
/// `c1`..`c8` come from the theme's slots so built-in logos pick up the theme
/// colors; `c9`..`c16` keep their defaults for art that uses more slots.
pub fn ascii_palette(theme: &Theme) -> HashMap<&'static str, &'static str> {
    let Some(p) = theme.palette else {
        return HashMap::new();
    };

    let mut entries: Vec<(&'static str, &'static str)> = Vec::with_capacity(16);
    entries.push(("c0", p.separator));
    for (index, code) in p.ascii.iter().enumerate() {
        let key: &'static str = Box::leak(format!("c{}", index + 1).into_boxed_str());
        entries.push((key, code));
    }
    for (index, code) in DEFAULT_ANSI_ALL_COLORS.iter().enumerate().skip(8) {
        let key: &'static str = Box::leak(format!("c{}", index + 1).into_boxed_str());
        entries.push((key, code));
    }

    color_palette(&entries)
}

/// Renders the `--list-themes` report.
///
/// Each row is a padded name followed by a swatch drawn in the theme's own
/// colors. Passing `false` (as `NO_COLOR` / `--no-color` do) prints plain text.
pub fn list_themes(color: bool) -> String {
    let width = THEMES
        .iter()
        .map(|theme| theme.name.len())
        .max()
        .unwrap_or(0);
    let mut out = String::new();

    for theme in THEMES {
        match (&theme.palette, color) {
            (Some(p), true) => {
                out.push_str(&format!(
                    "{}{:<width$}\x1b[0m ",
                    p.title,
                    theme.name,
                    width = width,
                ));
                for code in p.ascii {
                    out.push_str(code);
                    out.push('█');
                }
                out.push_str(&format!(
                    "\x1b[0m \x1b[38;5;245m{}\x1b[0m\n",
                    theme.description
                ));
            }
            _ => {
                out.push_str(&format!(
                    "{:<width$} ████████ {}\n",
                    theme.name,
                    theme.description,
                    width = width,
                ));
            }
        }
    }

    out
}

fn normalize(value: &str) -> String {
    value
        .trim()
        .to_ascii_lowercase()
        .replace(['-', '_', ' '], "")
}

/// Levenshtein edit distance between two strings, by code point.
fn levenshtein(a: &str, b: &str) -> usize {
    let a: Vec<char> = a.chars().collect();
    let b: Vec<char> = b.chars().collect();
    let mut prev: Vec<usize> = (0..=b.len()).collect();
    let mut current = vec![0; b.len() + 1];

    for (i, &ca) in a.iter().enumerate() {
        current[0] = i + 1;
        for (j, &cb) in b.iter().enumerate() {
            let cost = usize::from(ca != cb);
            current[j + 1] = (prev[j] + cost).min(prev[j + 1] + 1).min(current[j] + 1);
        }
        std::mem::swap(&mut prev, &mut current);
    }

    prev[b.len()]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::modules::utils::{colorize_text, get_distro_colors};

    const BEDROCK: &[&str] = &[
        "default",
        "catppuccin-mocha",
        "catppuccin-latte",
        "gruvbox-dark",
        "nord",
        "tokyo-night",
        "dracula",
        "solarized-dark",
        "monochrome",
    ];

    #[test]
    fn ships_every_documented_theme() {
        assert_eq!(names(), BEDROCK);
        assert_eq!(names()[0], DEFAULT_THEME_NAME);
    }

    #[test]
    fn theme_names_are_unique() {
        let mut seen = std::collections::HashSet::new();
        for theme in THEMES {
            assert!(seen.insert(theme.name), "duplicate theme {}", theme.name);
        }
    }

    #[test]
    fn lookup_is_case_insensitive_and_trimmed() {
        assert_eq!(lookup("nord").map(|t| t.name), Some("nord"));
        assert_eq!(lookup("  Nord ").map(|t| t.name), Some("nord"));
        assert!(lookup("nope").is_none());
    }

    #[test]
    fn unknown_theme_lists_valid_names_and_suggests() {
        let message = unknown_theme_message("nordd");
        assert!(message.contains("Unknown theme: \"nordd\""));
        assert!(message.contains("Did you mean \"nord\"?"));
        for name in BEDROCK {
            assert!(message.contains(name), "missing {name} in {message}");
        }
    }

    #[test]
    fn suggestion_tolerates_separator_spelling() {
        assert_eq!(suggest("gruvboxdark"), Some("gruvbox-dark"));
        assert_eq!(suggest("catppuccin_mocha"), Some("catppuccin-mocha"));
        assert_eq!(suggest("zzzzzzzzzz"), None);
    }

    #[test]
    fn every_non_default_theme_has_a_full_palette() {
        for theme in THEMES {
            if theme.name == DEFAULT_THEME_NAME {
                assert!(theme.palette.is_none());
                continue;
            }
            let palette = theme.palette.expect("named themes carry a palette");
            for code in [
                palette.title,
                palette.label,
                palette.value,
                palette.accent,
                palette.key,
                palette.separator,
                palette.error,
                palette.warn,
            ]
            .into_iter()
            .chain(palette.ascii)
            {
                assert!(code.starts_with("\x1b["), "bad ANSI code in {}", theme.name);
            }
            assert!(palette.value.starts_with("\x1b[0;"), "value resets first");
        }
    }

    #[test]
    fn cli_theme_overrides_config_theme() {
        let resolved = resolve(Some("nord"), Some("dracula"), false).unwrap();
        assert_eq!(resolved.theme.name, "nord");
        assert!(resolved.warning.is_none());
    }

    #[test]
    fn config_theme_applies_when_cli_is_silent() {
        let resolved = resolve(None, Some("dracula"), false).unwrap();
        assert_eq!(resolved.theme.name, "dracula");
    }

    #[test]
    fn no_theme_beats_cli_and_config() {
        let resolved = resolve(Some("dracula"), Some("nord"), true).unwrap();
        assert_eq!(resolved.theme.name, DEFAULT_THEME_NAME);
    }

    #[test]
    fn unknown_cli_theme_is_an_error() {
        let error = resolve(Some("dracul"), None, false).unwrap_err();
        assert!(error.contains("Unknown theme"));
        assert!(error.contains("dracula"));
    }

    #[test]
    fn unknown_config_theme_warns_and_falls_back() {
        let resolved = resolve(None, Some("nordd"), false).unwrap();
        assert_eq!(resolved.theme.name, DEFAULT_THEME_NAME);
        assert!(resolved.warning.unwrap().contains("did you mean \"nord\""));
    }

    #[test]
    fn palette_drives_role_placeholders() {
        let mut palette = get_distro_colors("arch");
        with_roles(&mut palette);
        apply(&mut palette, lookup("nord").unwrap());

        let line = colorize_text("${label}OS ${value}Linux\n".to_string(), &palette);
        let nord = lookup("nord").unwrap().palette.unwrap();
        assert_eq!(line, format!("{}OS {}Linux\n", nord.label, nord.value));
    }

    /// Regression guard: with no theme the role placeholders must colorize to
    /// exactly the bytes the old `${c1}` / `${reset}` layout produced.
    #[test]
    fn role_placeholders_match_legacy_bytes_without_theme() {
        let mut themed = get_distro_colors("arch");
        with_roles(&mut themed);
        apply(&mut themed, lookup(DEFAULT_THEME_NAME).unwrap());

        let legacy = get_distro_colors("arch");
        let new_line = colorize_text("${label}OS ${value}Linux\n".to_string(), &themed);
        let old_line = colorize_text("${c1}OS ${reset}Linux\n".to_string(), &legacy);
        assert_eq!(new_line, old_line);

        let new_title = colorize_text(
            "${title}me ${value}user ${accent}@${value}host${reset}\n".to_string(),
            &themed,
        );
        let old_title = colorize_text(
            "${c1}me ${reset}user ${c1}@${reset}host${reset}\n".to_string(),
            &legacy,
        );
        assert_eq!(new_title, old_title);
    }

    #[test]
    fn default_theme_does_not_touch_the_palette() {
        let base = get_distro_colors("arch");
        let mut after = base.clone();
        with_roles(&mut after);
        let mut joined = after.clone();
        apply(&mut joined, lookup(DEFAULT_THEME_NAME).unwrap());

        for (key, code) in &base {
            assert_eq!(joined.get(key), Some(code), "role {key} changed");
        }
    }

    #[test]
    fn themed_ascii_palette_uses_theme_slots() {
        let theme = lookup("gruvbox-dark").unwrap();
        let palette = ascii_palette(theme);
        assert_eq!(palette.get("c1"), Some(&theme.palette.unwrap().ascii[0]));
        assert_eq!(palette.get("c8"), Some(&theme.palette.unwrap().ascii[7]));
        assert!(palette.contains_key("c16"));
        assert_eq!(palette.get("reset"), Some(&"\x1b[0m"));
    }

    #[test]
    fn default_ascii_palette_is_empty() {
        assert!(ascii_palette(lookup(DEFAULT_THEME_NAME).unwrap()).is_empty());
    }

    #[test]
    fn plain_listing_has_no_ansi() {
        let listing = list_themes(false);
        for name in BEDROCK {
            assert!(listing.contains(name), "missing {name}");
        }
        assert!(!listing.contains('\x1b'));
    }

    #[test]
    fn colored_listing_uses_theme_codes() {
        let listing = list_themes(true);
        let nord = lookup("nord").unwrap().palette.unwrap();
        assert!(listing.contains(nord.label));
        assert!(listing.contains('█'));
    }
}
