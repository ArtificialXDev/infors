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
//!
//! User themes live in `<config>/infors/themes/*.jsonc` and are parsed at
//! startup. A file with the same name as a bundled theme shadows it; a file
//! that cannot be parsed is reported and skipped so the run always continues.

use std::collections::HashMap;
use std::io;
use std::path::{Path, PathBuf};

use serde_json::Value;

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

/// Palette fields a user theme file may set, in [`Palette`] order.
const ROLE_FIELDS: [&str; 8] = [
    "title",
    "label",
    "value",
    "accent",
    "key",
    "separator",
    "error",
    "warn",
];

/// The role codes used without a theme, mirroring [`with_roles`].
const DEFAULT_ROLES: [&str; 8] = [
    "\x1b[1;36m",
    "\x1b[1;36m",
    "\x1b[0m",
    "\x1b[1;36m",
    "\x1b[1;36m",
    "\x1b[0m",
    "\x1b[1;31m",
    "\x1b[1;33m",
];

/// Shown in diagnostics so a user can see the shape a color must have.
const ANSI_EXAMPLE: &str = "\\x1b[38;5;110m";

/// The directory scanned for user theme files.
///
/// `INFORS_THEMES_DIR` overrides the platform default, which is
/// `<config>/infors/themes` (`%APPDATA%\infors\themes` on Windows).
pub fn user_themes_dir() -> PathBuf {
    match std::env::var_os("INFORS_THEMES_DIR") {
        Some(dir) if !dir.is_empty() => PathBuf::from(dir),
        _ => crate::config::config_file("themes"),
    }
}

/// The user themes found on disk, plus the problems met while loading them.
#[derive(Debug, Default)]
pub struct UserThemes {
    themes: Vec<&'static Theme>,
    /// File stems that failed to load, so resolving one can explain why.
    rejected: Vec<String>,
    warnings: Vec<String>,
}

impl UserThemes {
    /// Loaded themes in file-name order.
    pub fn themes(&self) -> &[&'static Theme] {
        &self.themes
    }

    /// One ready-to-print message per problem, naming the file and field.
    pub fn warnings(&self) -> &[String] {
        &self.warnings
    }

    /// Looks up a user theme by name, case-insensitively and trimmed.
    pub fn find(&self, name: &str) -> Option<&'static Theme> {
        let needle = name.trim();
        self.themes
            .iter()
            .copied()
            .find(|theme| theme.name.eq_ignore_ascii_case(needle))
    }

    fn rejected(&self, name: &str) -> bool {
        let needle = normalize(name);
        self.rejected.iter().any(|stem| normalize(stem) == needle)
    }
}

/// Loads every `*.jsonc` file in the user themes directory.
pub fn load_user_themes() -> UserThemes {
    load_user_themes_from(&user_themes_dir())
}

/// Loads every `*.jsonc` file in `dir`.
///
/// A missing directory is normal and silent. A file that cannot be read,
/// decoded or parsed only produces a warning; the remaining themes still load.
pub fn load_user_themes_from(dir: &Path) -> UserThemes {
    let mut loaded = UserThemes::default();

    let entries = match std::fs::read_dir(dir) {
        Ok(entries) => entries,
        Err(err) if err.kind() == io::ErrorKind::NotFound => return loaded,
        Err(err) => {
            loaded
                .warnings
                .push(format!("Theme directory {}: {err}", dir.display()));
            return loaded;
        }
    };

    let mut files: Vec<PathBuf> = entries
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|path| path.is_file() && is_theme_file(path))
        .collect();
    files.sort();

    for path in files {
        if let Some(theme) = load_theme_file(&path, &mut loaded.warnings, &mut loaded.rejected) {
            loaded.themes.push(Box::leak(Box::new(theme)));
        }
    }

    loaded
}

fn is_theme_file(path: &Path) -> bool {
    path.extension()
        .is_some_and(|extension| extension.eq_ignore_ascii_case("jsonc"))
}

fn load_theme_file(
    path: &Path,
    warnings: &mut Vec<String>,
    rejected: &mut Vec<String>,
) -> Option<Theme> {
    let file = path
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_else(|| path.display().to_string());
    let stem = path
        .file_stem()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_else(|| file.clone());

    let bytes = match std::fs::read(path) {
        Ok(bytes) => bytes,
        Err(err) => {
            return reject(
                warnings,
                rejected,
                &file,
                &stem,
                format!("could not be read: {err}"),
            );
        }
    };
    let text = match String::from_utf8(bytes) {
        Ok(text) => text,
        Err(_) => {
            return reject(
                warnings,
                rejected,
                &file,
                &stem,
                "is not valid UTF-8".to_string(),
            );
        }
    };
    let value: Value = match json5::from_str(&text) {
        Ok(value) => value,
        Err(err) => {
            return reject(
                warnings,
                rejected,
                &file,
                &stem,
                format!("invalid JSONC: {err}"),
            );
        }
    };
    let draft = match parse_draft(&value, &stem) {
        Ok(draft) => draft,
        Err((name, detail)) => {
            return reject(
                warnings,
                rejected,
                &file,
                name.as_deref().unwrap_or(&stem),
                detail,
            );
        }
    };

    for note in &draft.notes {
        warnings.push(format!("Theme file \"{file}\": {note}"));
    }
    if !draft.missing.is_empty() {
        warnings.push(format!(
            "Theme file \"{file}\": {} missing or incomplete (using default colors)",
            join_fields(&draft.missing)
        ));
    }

    Some(draft.into_theme(&file))
}

fn reject(
    warnings: &mut Vec<String>,
    rejected: &mut Vec<String>,
    file: &str,
    name: &str,
    detail: String,
) -> Option<Theme> {
    warnings.push(format!(
        "Theme file \"{file}\": {detail} (skipped; \"{name}\" falls back to \"{DEFAULT_THEME_NAME}\")"
    ));
    rejected.push(name.to_string());
    None
}

/// A validated theme file: every palette slot is filled, with the defaults
/// standing in for the colors the file left out.
struct ThemeDraft {
    name: String,
    description: Option<String>,
    roles: [String; 8],
    ascii: [String; 8],
    missing: Vec<String>,
    notes: Vec<String>,
}

impl ThemeDraft {
    fn into_theme(self, file: &str) -> Theme {
        let description = self
            .description
            .unwrap_or_else(|| format!("user theme from {file}"));

        Theme {
            name: leak(&self.name),
            description: leak(&description),
            palette: Some(Palette {
                title: leak(&self.roles[0]),
                label: leak(&self.roles[1]),
                value: leak(&self.roles[2]),
                accent: leak(&self.roles[3]),
                key: leak(&self.roles[4]),
                separator: leak(&self.roles[5]),
                error: leak(&self.roles[6]),
                warn: leak(&self.roles[7]),
                ascii: std::array::from_fn(|index| leak(&self.ascii[index])),
            }),
        }
    }
}

fn parse_draft(value: &Value, stem: &str) -> Result<ThemeDraft, (Option<String>, String)> {
    let Some(object) = value.as_object() else {
        return Err((
            None,
            format!(
                "expected a JSON object with a \"palette\" section, found {}",
                json_type(value)
            ),
        ));
    };

    let name = match object.get("name") {
        None => stem.to_string(),
        Some(Value::String(name)) if !name.trim().is_empty() => name.trim().to_string(),
        Some(Value::String(_)) => {
            return Err((
                None,
                "field \"name\": expected a non-empty string".to_string(),
            ));
        }
        Some(other) => {
            return Err((
                None,
                format!(
                    "field \"name\": expected a string, found {}",
                    json_type(other)
                ),
            ));
        }
    };
    let expected = |detail: String| (Some(name.clone()), detail);

    let description = match object.get("description") {
        None => None,
        Some(Value::String(text)) => Some(text.clone()),
        Some(other) => {
            return Err(expected(format!(
                "field \"description\": expected a string, found {}",
                json_type(other)
            )));
        }
    };

    let mut notes = Vec::new();
    for key in object.keys() {
        if !matches!(key.as_str(), "$schema" | "name" | "description" | "palette") {
            notes.push(format!("unknown field \"{key}\" (ignored)"));
        }
    }

    let palette = match object.get("palette") {
        None => return Err(expected("missing the \"palette\" object".to_string())),
        Some(Value::Object(palette)) => palette,
        Some(other) => {
            return Err(expected(format!(
                "field \"palette\": expected an object, found {}",
                json_type(other)
            )));
        }
    };

    for key in palette.keys() {
        if !ROLE_FIELDS.contains(&key.as_str()) && key != "ascii" {
            notes.push(format!("unknown field \"palette.{key}\" (ignored)"));
        }
    }

    let mut roles: [String; 8] = std::array::from_fn(|index| DEFAULT_ROLES[index].to_string());
    let mut missing = Vec::new();
    for (index, field) in ROLE_FIELDS.iter().enumerate() {
        match palette.get(*field) {
            None => missing.push(format!("palette.{field}")),
            Some(Value::String(code)) => match ansi_code(code) {
                Some(code) => roles[index] = code.to_string(),
                None => {
                    return Err(expected(format!(
                        "field \"palette.{field}\": expected an ANSI color string such as \"{ANSI_EXAMPLE}\", found {}",
                        quoted(code)
                    )));
                }
            },
            Some(other) => {
                return Err(expected(format!(
                    "field \"palette.{field}\": expected a string, found {}",
                    json_type(other)
                )));
            }
        }
    }

    let mut ascii: [String; 8] =
        std::array::from_fn(|index| DEFAULT_ANSI_ALL_COLORS[index + 1].to_string());
    match palette.get("ascii") {
        None => missing.push("palette.ascii".to_string()),
        Some(Value::Array(items)) => {
            for (index, item) in items.iter().take(8).enumerate() {
                match item {
                    Value::String(code) => match ansi_code(code) {
                        Some(code) => ascii[index] = code.to_string(),
                        None => {
                            return Err(expected(format!(
                                "field \"palette.ascii[{index}]\": expected an ANSI color string such as \"{ANSI_EXAMPLE}\", found {}",
                                quoted(code)
                            )));
                        }
                    },
                    other => {
                        return Err(expected(format!(
                            "field \"palette.ascii[{index}]\": expected a string, found {}",
                            json_type(other)
                        )));
                    }
                }
            }
            if items.len() > 8 {
                notes.push(format!(
                    "field \"palette.ascii\": expected 8 color strings, found {} (extra entries ignored)",
                    items.len()
                ));
            }
            if items.len() < 8 {
                missing.push("palette.ascii".to_string());
            }
        }
        Some(other) => {
            return Err(expected(format!(
                "field \"palette.ascii\": expected an array of strings, found {}",
                json_type(other)
            )));
        }
    }

    Ok(ThemeDraft {
        name,
        description,
        roles,
        ascii,
        missing,
        notes,
    })
}

fn leak(value: &str) -> &'static str {
    Box::leak(value.to_string().into_boxed_str())
}

fn ansi_code(value: &str) -> Option<&str> {
    let code = value.trim();
    code.starts_with("\x1b[").then_some(code)
}

fn quoted(value: &str) -> String {
    let preview: String = value.trim().chars().take(40).collect();
    format!("{preview:?}")
}

fn json_type(value: &Value) -> &'static str {
    match value {
        Value::Null => "null",
        Value::Bool(_) => "a boolean",
        Value::Number(_) => "a number",
        Value::String(_) => "a string",
        Value::Array(_) => "an array",
        Value::Object(_) => "an object",
    }
}

fn join_fields(fields: &[String]) -> String {
    match fields {
        [] => String::new(),
        [only] => only.clone(),
        [first, second] => format!("{first} and {second}"),
        [head @ .., last] => format!("{} and {last}", head.join(", ")),
    }
}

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

/// Every bundled and user theme name, with user-only names appended.
fn all_names(user: &UserThemes) -> Vec<&'static str> {
    let mut names = names();
    for theme in user.themes() {
        if !THEMES
            .iter()
            .any(|bundled| bundled.name.eq_ignore_ascii_case(theme.name))
        {
            names.push(theme.name);
        }
    }
    names
}

/// Finds the closest theme name, bundled or user, for "did you mean" hints.
///
/// Matching is case-insensitive and ignores `-`/`_`, so `gruvboxdark` still
/// suggests `gruvbox-dark`. Names farther than a third of their length away
/// (minimum two edits) are not suggested.
pub fn suggest(name: &str, user: &UserThemes) -> Option<&'static str> {
    let needle = normalize(name);
    if needle.is_empty() {
        return None;
    }

    let mut best: Option<(usize, &'static str)> = None;
    for candidate in all_names(user) {
        let distance = levenshtein(&needle, &normalize(candidate));
        if distance < best.map(|(d, _)| d).unwrap_or(usize::MAX) {
            best = Some((distance, candidate));
        }
    }

    best.filter(|(distance, candidate)| {
        let len = normalize(candidate).len();
        *distance <= 2 || *distance * 3 <= len
    })
    .map(|(_, name)| name)
}

/// Builds the error shown for an unknown `--theme` value.
pub fn unknown_theme_message(name: &str, user: &UserThemes) -> String {
    let mut message = format!("Unknown theme: \"{name}\"");
    if let Some(candidate) = suggest(name, user) {
        message.push_str(&format!("\nDid you mean \"{candidate}\"?"));
    }
    message.push_str(&format!("\nValid themes: {}", all_names(user).join(", ")));
    message.push_str("\nRun `infors --list-themes` to preview them.");
    message
}

/// Outcome of resolving the theme from config and CLI.
#[derive(Debug)]
pub struct ResolvedTheme {
    pub theme: &'static Theme,
    /// Set when the requested theme could not be used.
    pub warnings: Vec<String>,
}

/// Resolves the active theme.
///
/// Precedence, highest first: `--no-theme`, `--theme`, the config `theme` key,
/// then the built-in default. A user theme file shadows a bundled theme with
/// the same name. Unknown CLI values are an error; unknown or unusable config
/// values fall back to the default with a warning instead of failing.
pub fn resolve(
    cli: Option<&str>,
    config: Option<&str>,
    no_theme: bool,
    user: &UserThemes,
) -> Result<ResolvedTheme, String> {
    let builtin = lookup(DEFAULT_THEME_NAME).expect("bundled default theme must exist");

    if no_theme {
        return Ok(ResolvedTheme {
            theme: builtin,
            warnings: Vec::new(),
        });
    }

    if let Some(name) = cli.map(str::trim).filter(|value| !value.is_empty()) {
        if let Some(theme) = user.find(name) {
            return Ok(ResolvedTheme {
                theme,
                warnings: Vec::new(),
            });
        }
        if user.rejected(name) {
            return Ok(ResolvedTheme {
                theme: builtin,
                warnings: vec![format!(
                    "Theme \"{name}\": the theme file could not be loaded (see the warning above); using \"{DEFAULT_THEME_NAME}\""
                )],
            });
        }
        let theme = lookup(name).ok_or_else(|| unknown_theme_message(name, user))?;
        return Ok(ResolvedTheme {
            theme,
            warnings: Vec::new(),
        });
    }

    if let Some(name) = config.map(str::trim).filter(|value| !value.is_empty()) {
        if let Some(theme) = user.find(name) {
            return Ok(ResolvedTheme {
                theme,
                warnings: Vec::new(),
            });
        }
        if user.rejected(name) {
            return Ok(ResolvedTheme {
                theme: builtin,
                warnings: vec![format!(
                    "Config: theme: \"{name}\" could not be loaded (using \"{DEFAULT_THEME_NAME}\")"
                )],
            });
        }
        return Ok(match lookup(name) {
            Some(theme) => ResolvedTheme {
                theme,
                warnings: Vec::new(),
            },
            None => ResolvedTheme {
                theme: builtin,
                warnings: vec![format!(
                    "Config: theme: unknown value \"{name}\"{} (using \"{DEFAULT_THEME_NAME}\")",
                    suggest(name, user)
                        .map(|candidate| format!(", did you mean \"{candidate}\"?"))
                        .unwrap_or_default()
                )],
            },
        });
    }

    Ok(ResolvedTheme {
        theme: builtin,
        warnings: Vec::new(),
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
/// colors and the source of the theme (`bundled` or `user`). Passing `false`
/// (as `NO_COLOR` / `--no-color` do) prints plain text.
pub fn list_themes(color: bool, user: &UserThemes) -> String {
    let rows: Vec<(&Theme, &'static str)> = THEMES
        .iter()
        .map(|theme| (theme, "bundled"))
        .chain(user.themes().iter().map(|theme| (*theme, "user")))
        .collect();
    let width = rows
        .iter()
        .map(|(theme, _)| theme.name.len())
        .max()
        .unwrap_or(0);
    let mut out = String::new();

    for (theme, origin) in rows {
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
                    "\x1b[0m {:<7} \x1b[38;5;245m{}\x1b[0m\n",
                    origin, theme.description
                ));
            }
            _ => {
                out.push_str(&format!(
                    "{:<width$} ████████ {:<7} {}\n",
                    theme.name,
                    origin,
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
        let message = unknown_theme_message("nordd", &UserThemes::default());
        assert!(message.contains("Unknown theme: \"nordd\""));
        assert!(message.contains("Did you mean \"nord\"?"));
        for name in BEDROCK {
            assert!(message.contains(name), "missing {name} in {message}");
        }
    }

    #[test]
    fn suggestion_tolerates_separator_spelling() {
        assert_eq!(
            suggest("gruvboxdark", &UserThemes::default()),
            Some("gruvbox-dark")
        );
        assert_eq!(
            suggest("catppuccin_mocha", &UserThemes::default()),
            Some("catppuccin-mocha")
        );
        assert_eq!(suggest("zzzzzzzzzz", &UserThemes::default()), None);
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
        let resolved =
            resolve(Some("nord"), Some("dracula"), false, &UserThemes::default()).unwrap();
        assert_eq!(resolved.theme.name, "nord");
        assert!(resolved.warnings.is_empty());
    }

    #[test]
    fn config_theme_applies_when_cli_is_silent() {
        let resolved = resolve(None, Some("dracula"), false, &UserThemes::default()).unwrap();
        assert_eq!(resolved.theme.name, "dracula");
    }

    #[test]
    fn no_theme_beats_cli_and_config() {
        let resolved =
            resolve(Some("dracula"), Some("nord"), true, &UserThemes::default()).unwrap();
        assert_eq!(resolved.theme.name, DEFAULT_THEME_NAME);
    }

    #[test]
    fn unknown_cli_theme_is_an_error() {
        let error = resolve(Some("dracul"), None, false, &UserThemes::default()).unwrap_err();
        assert!(error.contains("Unknown theme"));
        assert!(error.contains("dracula"));
    }

    #[test]
    fn unknown_config_theme_warns_and_falls_back() {
        let resolved = resolve(None, Some("nordd"), false, &UserThemes::default()).unwrap();
        assert_eq!(resolved.theme.name, DEFAULT_THEME_NAME);
        assert!(
            resolved
                .warnings
                .iter()
                .any(|warning| warning.contains("did you mean \"nord\""))
        );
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
        let listing = list_themes(false, &UserThemes::default());
        for name in BEDROCK {
            assert!(listing.contains(name), "missing {name}");
        }
        assert!(!listing.contains('\x1b'));
        assert!(listing.contains("bundled"));
    }

    #[test]
    fn colored_listing_uses_theme_codes() {
        let listing = list_themes(true, &UserThemes::default());
        let nord = lookup("nord").unwrap().palette.unwrap();
        assert!(listing.contains(nord.label));
        assert!(listing.contains('█'));
    }

    /// Writes a complete theme file for `palette`, using `\u001b` string
    /// escapes so the fixture stays valid JSON5.
    fn theme_file(name: &str, palette: &Palette) -> String {
        let code = |code: &str| format!("\"{}\"", code.replace('\u{1b}', "\\u001b"));
        let roles = [
            ("title", palette.title),
            ("label", palette.label),
            ("value", palette.value),
            ("accent", palette.accent),
            ("key", palette.key),
            ("separator", palette.separator),
            ("error", palette.error),
            ("warn", palette.warn),
        ];
        let mut fields = String::new();
        for (field, value) in roles {
            fields.push_str(&format!("    \"{field}\": {},\n", code(value)));
        }
        let ascii = palette
            .ascii
            .iter()
            .map(|value| code(value))
            .collect::<Vec<_>>()
            .join(", ");
        format!(
            "{{\n  \"name\": \"{name}\",\n  \"palette\": {{\n{fields}    \"ascii\": [{ascii}]\n  }}\n}}\n"
        )
    }

    fn root(dir: &crate::test_utils::TempDir) -> std::path::PathBuf {
        dir.write("root-marker.txt", "")
            .parent()
            .expect("temp dir root")
            .to_path_buf()
    }

    fn load(dir: &crate::test_utils::TempDir) -> UserThemes {
        load_user_themes_from(&root(dir))
    }

    fn rendered(theme: &Theme) -> String {
        let mut palette = get_distro_colors("arch");
        with_roles(&mut palette);
        apply(&mut palette, theme);
        colorize_text(
            "${title}me ${value}user ${accent}@${value}host\n${label}OS ${value}Linux${separator} | ${error}err ${warn}warn\n"
                .to_string(),
            &palette,
        )
    }

    #[test]
    fn loads_a_valid_theme_file() {
        let dir = crate::test_utils::TempDir::new("theme-valid");
        let nord = lookup("nord").unwrap().palette.unwrap();
        dir.write("nordish.jsonc", &theme_file("nordish", &nord));

        let users = load(&dir);
        assert!(users.warnings().is_empty(), "{:?}", users.warnings());

        let theme = users.find("nordish").expect("theme loaded");
        assert_eq!(theme.palette.unwrap(), nord);
    }

    #[test]
    fn theme_name_defaults_to_the_file_stem() {
        let dir = crate::test_utils::TempDir::new("theme-stem");
        let nord = lookup("nord").unwrap().palette.unwrap();
        dir.write(
            "stem-name.jsonc",
            &theme_file("ignored", &nord).replace("\"name\": \"ignored\",\n", ""),
        );

        let users = load(&dir);
        assert!(users.find("stem-name").is_some(), "{:?}", users.warnings());
    }

    #[test]
    fn unknown_fields_warn_and_still_load() {
        let dir = crate::test_utils::TempDir::new("theme-unknown-fields");
        dir.write(
            "extra.jsonc",
            "{ palette: { title: \"\\x1b[1;36m\", lable: \"\\x1b[0m\" }, colour: \"red\" }",
        );

        let users = load(&dir);
        assert_eq!(users.themes().len(), 1);
        assert!(
            users
                .warnings()
                .iter()
                .any(|warning| warning.contains("unknown field \"palette.lable\" (ignored)")),
            "{:?}",
            users.warnings()
        );
        assert!(
            users
                .warnings()
                .iter()
                .any(|warning| warning.contains("unknown field \"colour\" (ignored)")),
            "{:?}",
            users.warnings()
        );
    }

    #[test]
    fn wrong_types_report_file_field_and_expected_type() {
        let dir = crate::test_utils::TempDir::new("theme-wrong-type");
        dir.write("bad.jsonc", "{ palette: { title: 42 } }");

        let users = load(&dir);
        assert!(users.themes().is_empty());

        let warning = users.warnings().first().expect("a warning");
        assert!(warning.contains("bad.jsonc"), "{warning}");
        assert!(warning.contains("field \"palette.title\""), "{warning}");
        assert!(warning.contains("expected a string"), "{warning}");
        assert!(warning.contains("found a number"), "{warning}");
        assert!(warning.contains("skipped"), "{warning}");

        let resolved = resolve(Some("bad"), None, false, &users).unwrap();
        assert_eq!(resolved.theme.name, DEFAULT_THEME_NAME);
        assert_eq!(resolved.warnings.len(), 1);
        assert!(resolved.warnings[0].contains("\"bad\""));
    }

    #[test]
    fn non_ansi_color_is_rejected_with_an_example() {
        let dir = crate::test_utils::TempDir::new("theme-bad-color");
        dir.write("red.jsonc", "{ palette: { title: \"red\" } }");

        let users = load(&dir);
        assert!(users.themes().is_empty());
        let warning = users.warnings().first().expect("a warning");
        assert!(warning.contains("red.jsonc"), "{warning}");
        assert!(warning.contains("field \"palette.title\""), "{warning}");
        assert!(warning.contains("ANSI color string"), "{warning}");
    }

    #[test]
    fn missing_colors_fall_back_and_warn_once() {
        let dir = crate::test_utils::TempDir::new("theme-missing");
        dir.write(
            "partial.jsonc",
            "{ palette: { title: \"\\x1b[1;38;5;110m\" } }",
        );

        let users = load(&dir);
        assert!(users.warnings().iter().any(|warning| {
            warning.contains("missing or incomplete")
                && warning.contains("palette.label")
                && warning.contains("palette.value")
                && warning.contains("palette.ascii")
        }));

        let theme = users.find("partial").expect("theme loaded");
        let palette = theme.palette.expect("palette");
        assert_eq!(palette.title, "\x1b[1;38;5;110m");
        assert_eq!(palette.label, DEFAULT_ROLES[1]);
        assert_eq!(palette.warn, DEFAULT_ROLES[7]);
        assert_eq!(palette.ascii[0], DEFAULT_ANSI_ALL_COLORS[1]);
        assert_eq!(palette.ascii[7], DEFAULT_ANSI_ALL_COLORS[8]);

        let incomplete = users
            .warnings()
            .iter()
            .filter(|warning| warning.contains("missing or incomplete"))
            .count();
        assert_eq!(incomplete, 1);
    }

    #[test]
    fn user_theme_shadows_a_bundled_name() {
        let dir = crate::test_utils::TempDir::new("theme-shadow");
        let mut palette = lookup("nord").unwrap().palette.unwrap();
        palette.title = "\x1b[1;38;5;201m";
        palette.label = "\x1b[38;5;202m";
        dir.write("nord.jsonc", &theme_file("nord", &palette));

        let users = load(&dir);
        let resolved = resolve(Some("nord"), None, false, &users).unwrap();
        assert_eq!(resolved.theme.name, "nord");
        assert_eq!(resolved.theme.palette.unwrap().title, "\x1b[1;38;5;201m");
        assert!(resolved.theme.description.starts_with("user theme from"));

        let no_theme = resolve(Some("nord"), None, true, &users).unwrap();
        assert_eq!(
            no_theme.theme.palette,
            lookup(DEFAULT_THEME_NAME).unwrap().palette
        );
    }

    #[test]
    fn user_theme_renders_like_the_equivalent_bundled_theme() {
        let dir = crate::test_utils::TempDir::new("theme-equivalent");
        let bundled = lookup("nord").unwrap();
        dir.write("nord.jsonc", &theme_file("nord", &bundled.palette.unwrap()));

        let users = load(&dir);
        assert!(users.warnings().is_empty(), "{:?}", users.warnings());

        let resolved = resolve(None, Some("nord"), false, &users).unwrap();
        assert_eq!(resolved.theme.palette, bundled.palette);
        assert_eq!(rendered(resolved.theme), rendered(bundled));
    }

    #[test]
    fn garbage_and_non_utf8_files_are_skipped() {
        let dir = crate::test_utils::TempDir::new("theme-garbage");
        let binary = dir.write("binary.jsonc", "");
        std::fs::write(binary, [0xff, 0xfe, 0x00]).expect("write bytes");
        dir.write("garbage.jsonc", "{ palette: ");
        dir.write("array.jsonc", "[]");

        let users = load(&dir);
        assert!(users.themes().is_empty());
        assert!(
            users.warnings().iter().any(|warning| {
                warning.contains("binary.jsonc") && warning.contains("not valid UTF-8")
            }),
            "{:?}",
            users.warnings()
        );
        assert!(
            users.warnings().iter().any(|warning| {
                warning.contains("garbage.jsonc") && warning.contains("invalid JSONC")
            }),
            "{:?}",
            users.warnings()
        );
        assert!(
            users.warnings().iter().any(|warning| {
                warning.contains("array.jsonc") && warning.contains("expected a JSON object")
            }),
            "{:?}",
            users.warnings()
        );
    }

    #[test]
    fn empty_or_missing_themes_directory_is_silent() {
        let dir = crate::test_utils::TempDir::new("theme-empty");
        dir.write("notes.txt", "not a theme");
        dir.write("also.json", "{}");

        let users = load(&dir);
        assert!(users.themes().is_empty());
        assert!(users.warnings().is_empty(), "{:?}", users.warnings());

        let anchor = dir.write("nested/keep.txt", "");
        let nested = anchor.parent().expect("nested dir").join("themes");
        let missing = load_user_themes_from(&nested);
        assert!(missing.themes().is_empty());
        assert!(missing.warnings().is_empty(), "{:?}", missing.warnings());
    }

    #[test]
    fn listing_marks_the_origin_without_moving_the_swatch() {
        let dir = crate::test_utils::TempDir::new("theme-listing");
        let nord = lookup("nord").unwrap().palette.unwrap();
        dir.write("mine.jsonc", &theme_file("mine", &nord));

        let users = load(&dir);
        let plain = list_themes(false, &users);

        assert!(plain.lines().any(|line| line.starts_with("mine")
            && line.contains("user")
            && !line.contains("bundled")));
        assert!(
            plain
                .lines()
                .any(|line| line.starts_with("nord ") && line.contains("bundled"))
        );
        assert!(!plain.contains('\x1b'));

        let swatch_columns: std::collections::HashSet<usize> = plain
            .lines()
            .map(|line| line.find('█').expect("every row has a swatch"))
            .collect();
        assert_eq!(swatch_columns.len(), 1, "{plain}");
    }

    #[test]
    fn themes_dir_can_be_overridden() {
        let lock = crate::test_utils::EnvLock::acquire(&["INFORS_THEMES_DIR"]);
        let dir = crate::test_utils::TempDir::new("theme-dir-override");
        let custom = dir.write("marker.txt", "");
        let custom = custom.parent().expect("temp dir root");

        lock.set_var("INFORS_THEMES_DIR", custom.to_str().expect("utf-8 path"));
        assert_eq!(user_themes_dir(), custom);

        lock.set_var("INFORS_THEMES_DIR", "");
        assert!(
            user_themes_dir().ends_with("infors/themes")
                || user_themes_dir().ends_with("infors\\themes")
        );
    }

    #[test]
    fn shipped_example_theme_parses() {
        let assets = Path::new(env!("CARGO_MANIFEST_DIR")).join("assets");
        let users = load_user_themes_from(&assets);
        assert!(users.warnings().is_empty(), "{:?}", users.warnings());
        assert!(users.find("nord-ish").is_some(), "example theme missing");
    }

    #[test]
    fn rejected_name_is_not_part_of_the_unknown_theme_error() {
        let dir = crate::test_utils::TempDir::new("theme-rejected-hint");
        dir.write("broken.jsonc", "{ palette: { title: 1 } }");
        let users = load(&dir);

        let error = resolve(Some("nordd"), None, false, &users).unwrap_err();
        assert!(error.contains("Did you mean \"nord\"?"), "{error}");
        assert!(!error.contains("broken"), "{error}");
    }

    #[test]
    fn user_theme_names_are_listed_and_suggested() {
        let dir = crate::test_utils::TempDir::new("theme-suggest");
        let nord = lookup("nord").unwrap().palette.unwrap();
        dir.write("mine-mocha.jsonc", &theme_file("mine-mocha", &nord));
        let users = load(&dir);

        let message = unknown_theme_message("mine-moch", &users);
        assert!(message.contains("mine-mocha"), "{message}");
        assert!(
            message.contains("Did you mean \"mine-mocha\"?"),
            "{message}"
        );
    }
}
