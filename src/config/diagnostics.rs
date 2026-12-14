//! Non-fatal validation helpers for `config.jsonc`.
//!
//! Two jobs live here:
//!
//! * unknown-key and unknown-module detection with "did you mean" suggestions,
//!   reported as warnings so existing configs keep working, and
//! * error attribution: turning a parser error into a `line:column` plus the
//!   offending key path, so `infors config check` can point at the exact typo.

use crate::config::settings::Config;
use serde_json::Value;
use serde_json::map::Map;

/// Keys accepted at the root of the config file.
pub const ROOT_KEYS: &[&str] = &[
    "$schema", "theme", "logo", "cache", "flags", "modules", "layout",
];

/// Keys accepted inside the `flags` object.
pub const FLAGS_KEYS: &[&str] = &[
    "ascii_distro",
    "ascii_colors",
    "battery_display",
    "color_blocks",
    "cpu_brand",
    "cpu_cores",
    "cpu_frequency",
    "cpu_speed",
    "cpu_temp",
    "cpu_show_temp",
    "custom_ascii_path",
    "de_version",
    "distro_display",
    "disk_display",
    "disk_subtitle",
    "disk_paths",
    "memory_percent",
    "memory_unit",
    "package_managers",
    "refresh_rate",
    "shell_path",
    "shell_version",
    "uptime_shorthand",
    "os_age_shorthand",
];

/// Keys accepted inside the optional `cache` object.
pub const CACHE_KEYS: &[&str] = &["enabled", "ttl_seconds", "dir", "max_bytes"];

/// Keys accepted inside the optional `logo` object.
pub const LOGO_KEYS: &[&str] = &["type", "source", "padding"];

/// Keys accepted inside `logo.padding`.
pub const PADDING_KEYS: &[&str] = &["top", "right", "left"];

/// Keys accepted inside a module entry object.
pub const MODULE_KEYS: &[&str] = &["type", "key", "label", "field", "format", "text"];

/// A key (or module) that the config does not understand.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnknownEntry {
    /// Location of the offending key, such as `flags` or `modules[2]`.
    pub path: String,
    /// The unknown key or module name.
    pub key: String,
    /// Closest known key, when one is close enough to be useful.
    pub suggestion: Option<String>,
    /// Byte offset of the key token, when the entry is a key rather than a
    /// module name used as a value.
    pub offset: Option<usize>,
}

impl UnknownEntry {
    /// Dotted path of the offending key, matching [`KeySite::path`].
    fn key_path(&self) -> String {
        if self.path == "root" || self.path.is_empty() {
            self.key.clone()
        } else {
            format!("{}.{}", self.path, self.key)
        }
    }

    /// 1-based `(line, column)` of the offending key, when it could be located.
    pub fn position(&self, source: &str) -> Option<(usize, usize)> {
        self.offset.map(|offset| line_column(source, offset))
    }

    /// Renders the warning shown on stderr, for example:
    /// `unknown key "memmory_unit" in flags (did you mean "memory_unit"?)`.
    pub fn warning(&self) -> String {
        let what = if self.path.starts_with("modules") {
            "module"
        } else {
            "key"
        };
        let where_ = if self.path == "root" {
            "at the top level".to_string()
        } else {
            format!("in {}", self.path)
        };
        match &self.suggestion {
            Some(suggestion) => format!(
                "unknown {what} \"{}\" {where_} (did you mean \"{suggestion}\"?)",
                self.key
            ),
            None => format!("unknown {what} \"{}\" {where_}", self.key),
        }
    }
}

/// Returns the closest candidate within a small edit distance.
///
/// The tolerance grows with the length of the input so short keys stay strict
/// (`cpu` does not suggest `de`) while long ones tolerate a couple of typos.
pub fn suggest(unknown: &str, candidates: &[&str]) -> Option<String> {
    let needle = unknown.to_ascii_lowercase();
    let limit = (needle.chars().count().max(3) / 3).clamp(1, 3);

    let mut best: Option<(usize, &str)> = None;
    for candidate in candidates {
        let distance = edit_distance(&needle, &candidate.to_ascii_lowercase());
        if distance <= limit && best.is_none_or(|(best_distance, _)| distance < best_distance) {
            best = Some((distance, candidate));
        }
    }
    best.map(|(_, candidate)| candidate.to_string())
}

/// Levenshtein distance over characters.
fn edit_distance(a: &str, b: &str) -> usize {
    let a: Vec<char> = a.chars().collect();
    let b: Vec<char> = b.chars().collect();

    let mut previous: Vec<usize> = (0..=b.len()).collect();
    let mut current = vec![0usize; b.len() + 1];

    for (i, a_char) in a.iter().enumerate() {
        current[0] = i + 1;
        for (j, b_char) in b.iter().enumerate() {
            let substitution = previous[j] + usize::from(a_char != b_char);
            current[j + 1] = substitution.min(previous[j + 1] + 1).min(current[j] + 1);
        }
        std::mem::swap(&mut previous, &mut current);
    }

    previous[b.len()]
}

/// Every module name accepted in the `modules` array, including pseudo-entries.
pub fn known_modules() -> Vec<&'static str> {
    let mut names = crate::core::module_names();
    names.push("custom");
    names.push("break");
    names
}

/// Collects unknown keys and modules from a config source.
///
/// Unparsable sources yield an empty list: syntax problems are reported by the
/// parser itself and there is no tree to walk.
pub fn unknown_entries(source: &str) -> Vec<UnknownEntry> {
    let Ok(value) = json5::from_str::<Value>(source) else {
        return Vec::new();
    };

    let mut found = Vec::new();
    if let Value::Object(root) = &value {
        walk_root(root, &mut found);
    }

    let sites = key_sites(source);
    for entry in &mut found {
        let path = entry.key_path();
        entry.offset = sites
            .iter()
            .find(|site| site.path == path)
            .map(|site| site.offset);
    }
    found.sort_by_key(|entry| (entry.offset.is_none(), entry.offset.unwrap_or(0)));
    found
}

fn walk_root(root: &Map<String, Value>, found: &mut Vec<UnknownEntry>) {
    for (key, value) in root {
        if !ROOT_KEYS.contains(&key.as_str()) {
            push(found, "root", key, ROOT_KEYS);
            continue;
        }

        match key.as_str() {
            "flags" => {
                if let Value::Object(flags) = value {
                    for flag in flags.keys() {
                        if !FLAGS_KEYS.contains(&flag.as_str()) {
                            push(found, "flags", flag, FLAGS_KEYS);
                        }
                    }
                }
            }
            "cache" => {
                if let Value::Object(cache) = value {
                    for cache_key in cache.keys() {
                        if !CACHE_KEYS.contains(&cache_key.as_str()) {
                            push(found, "cache", cache_key, CACHE_KEYS);
                        }
                    }
                }
            }
            "logo" => {
                if let Value::Object(logo) = value {
                    for (logo_key, logo_value) in logo {
                        if !LOGO_KEYS.contains(&logo_key.as_str()) {
                            push(found, "logo", logo_key, LOGO_KEYS);
                            continue;
                        }
                        if logo_key == "padding"
                            && let Value::Object(padding) = logo_value
                        {
                            for padding_key in padding.keys() {
                                if !PADDING_KEYS.contains(&padding_key.as_str()) {
                                    push(found, "logo.padding", padding_key, PADDING_KEYS);
                                }
                            }
                        }
                    }
                }
            }
            "modules" | "layout" => {
                if let Value::Array(entries) = value {
                    let modules = known_modules();
                    for (index, entry) in entries.iter().enumerate() {
                        let path = format!("{key}[{index}]");
                        let Value::Object(entry) = entry else {
                            continue;
                        };
                        for entry_key in entry.keys() {
                            if !MODULE_KEYS.contains(&entry_key.as_str()) {
                                push(found, &path, entry_key, MODULE_KEYS);
                            }
                        }
                        if let Some(Value::String(module_type)) = entry.get("type") {
                            let trimmed = module_type.trim();
                            let normalized = trimmed.to_ascii_lowercase().replace('-', "_");
                            let known = modules.iter().any(|name| *name == normalized);
                            if !known && !trimmed.is_empty() {
                                push(found, &path, module_type, &modules);
                            }
                        }
                    }
                }
            }
            _ => {}
        }
    }
}

fn push(found: &mut Vec<UnknownEntry>, path: &str, key: &str, candidates: &[&str]) {
    let suggestion = suggest(key, candidates);
    found.push(UnknownEntry {
        path: path.to_string(),
        key: key.to_string(),
        suggestion,
        offset: None,
    });
}

/// A key location recorded while scanning the raw source text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KeySite {
    /// Dotted path of the key (`flags.memory_unit`, `modules[2].type`).
    pub path: String,
    /// Byte offset where the key token starts.
    pub offset: usize,
}

/// Scans raw JSONC and records where every object key starts.
///
/// This is intentionally a scanner rather than a parser: it only has to track
/// strings, comments, and bracket nesting well enough to map a parser-reported
/// position back to a key path.
pub fn key_sites(source: &str) -> Vec<KeySite> {
    #[derive(Clone)]
    struct Frame {
        array: bool,
        path: String,
        index: usize,
        pending: Option<String>,
    }

    let bytes = source.as_bytes();
    let mut sites = Vec::new();
    let mut stack: Vec<Frame> = Vec::new();
    let mut i = 0;

    while i < bytes.len() {
        match bytes[i] {
            b'/' if bytes.get(i + 1) == Some(&b'/') => {
                i = source[i..].find('\n').map_or(bytes.len(), |n| i + n + 1);
            }
            b'/' if bytes.get(i + 1) == Some(&b'*') => {
                i = source[i + 2..]
                    .find("*/")
                    .map_or(bytes.len(), |n| i + 2 + n + 2);
            }
            b'"' | b'\'' => {
                let (content, next) = read_string(source, i);
                let after = skip_trivia(source, next);
                let in_object = stack.last().is_some_and(|frame| !frame.array);
                if in_object && bytes.get(after) == Some(&b':') {
                    if let Some(frame) = stack.last_mut() {
                        frame.pending = Some(content.clone());
                    }
                    let parent = stack
                        .last()
                        .map(|frame| frame.path.clone())
                        .unwrap_or_default();
                    let path = if parent.is_empty() {
                        content.clone()
                    } else {
                        format!("{parent}.{content}")
                    };
                    sites.push(KeySite { path, offset: i });
                }
                i = next;
            }
            b'{' | b'[' => {
                let array = bytes[i] == b'[';
                let path = match stack.last_mut() {
                    Some(parent) if parent.array => format!("{}[{}]", parent.path, parent.index),
                    Some(parent) => {
                        let key = parent.pending.take().unwrap_or_default();
                        if parent.path.is_empty() {
                            key
                        } else if key.is_empty() {
                            parent.path.clone()
                        } else {
                            format!("{}.{}", parent.path, key)
                        }
                    }
                    None => String::new(),
                };
                stack.push(Frame {
                    array,
                    path,
                    index: 0,
                    pending: None,
                });
                i += 1;
            }
            b'}' | b']' => {
                stack.pop();
                i += 1;
            }
            b',' => {
                if let Some(frame) = stack.last_mut()
                    && frame.array
                {
                    frame.index += 1;
                }
                i += 1;
            }
            byte if byte.is_ascii_alphabetic() || byte == b'_' || byte == b'$' => {
                let start = i;
                while bytes.get(i).is_some_and(|byte| {
                    byte.is_ascii_alphanumeric() || *byte == b'_' || *byte == b'$'
                }) {
                    i += 1;
                }
                let identifier = &source[start..i];
                let after = skip_trivia(source, i);
                let in_object = stack.last().is_some_and(|frame| !frame.array);
                if in_object && bytes.get(after) == Some(&b':') {
                    if let Some(frame) = stack.last_mut() {
                        frame.pending = Some(identifier.to_string());
                    }
                    let parent = stack
                        .last()
                        .map(|frame| frame.path.clone())
                        .unwrap_or_default();
                    let path = if parent.is_empty() {
                        identifier.to_string()
                    } else {
                        format!("{parent}.{identifier}")
                    };
                    sites.push(KeySite {
                        path,
                        offset: start,
                    });
                }
            }
            _ => i += 1,
        }
    }

    sites
}

fn read_string(source: &str, start: usize) -> (String, usize) {
    let bytes = source.as_bytes();
    let quote = bytes[start];
    let mut content = String::new();
    let mut i = start + 1;

    while i < bytes.len() {
        match bytes[i] {
            b'\\' => {
                if let Some(escaped) = source[i + 1..].chars().next() {
                    content.push(escaped);
                    i += 1 + escaped.len_utf8();
                } else {
                    i += 1;
                }
            }
            byte if byte == quote => return (content, i + 1),
            _ => {
                if let Some(character) = source[i..].chars().next() {
                    content.push(character);
                    i += character.len_utf8();
                } else {
                    break;
                }
            }
        }
    }

    (content, i)
}

fn skip_trivia(source: &str, mut i: usize) -> usize {
    let bytes = source.as_bytes();
    loop {
        while bytes.get(i).is_some_and(u8::is_ascii_whitespace) {
            i += 1;
        }
        if bytes.get(i) == Some(&b'/') && bytes.get(i + 1) == Some(&b'/') {
            i = source[i..].find('\n').map_or(bytes.len(), |n| i + n + 1);
        } else if bytes.get(i) == Some(&b'/') && bytes.get(i + 1) == Some(&b'*') {
            i = source[i + 2..]
                .find("*/")
                .map_or(bytes.len(), |n| i + 2 + n + 2);
        } else {
            return i;
        }
    }
}

/// Converts a byte offset into a 1-based `(line, column)` pair.
pub fn line_column(source: &str, offset: usize) -> (usize, usize) {
    let offset = offset.min(source.len());
    let mut line = 1;
    let mut column = 1;
    for byte in source[..offset].bytes() {
        if byte == b'\n' {
            line += 1;
            column = 1;
        } else if (byte & 0xC0) != 0x80 {
            column += 1;
        }
    }
    (line, column)
}

/// Converts a 1-based `(line, column)` pair into a byte offset.
pub fn offset_of(source: &str, line: usize, column: usize) -> usize {
    let mut current_line = 1;
    let mut current_column = 1;
    for (offset, byte) in source.bytes().enumerate() {
        if current_line == line && current_column == column {
            return offset;
        }
        if byte == b'\n' {
            current_line += 1;
            current_column = 1;
        } else if (byte & 0xC0) != 0x80 {
            current_column += 1;
        }
    }
    source.len()
}

/// Finds the key whose value encloses the given byte offset.
pub fn key_at(source: &str, offset: usize) -> Option<KeySite> {
    key_sites(source)
        .into_iter()
        .filter(|site| site.offset <= offset)
        .max_by_key(|site| site.offset)
}

/// A non-fatal problem found while checking a config.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Warning {
    /// What is wrong, e.g. `unknown key "memmory_unit" in flags`.
    pub message: String,
    /// 1-based line of the offending key, when it could be located.
    pub line: Option<usize>,
    /// 1-based column of the offending key, when it could be located.
    pub column: Option<usize>,
}

impl Warning {
    fn at(message: String, position: Option<(usize, usize)>) -> Self {
        Self {
            message,
            line: position.map(|(line, _)| line),
            column: position.map(|(_, column)| column),
        }
    }
}

/// The verdict of `config check`.
#[derive(Debug)]
pub enum CheckOutcome {
    /// The file parsed; `warnings` lists anything suspicious but non-fatal.
    Ok {
        warnings: Vec<Warning>,
        flags: usize,
        modules: usize,
    },
    /// The file did not parse.
    Failed {
        line: usize,
        column: usize,
        key: Option<String>,
        message: String,
        hint: String,
    },
}

/// Parses `source` and reports either the warnings it carries or a precise error.
pub fn check(source: &str) -> CheckOutcome {
    match json5::from_str::<Config>(source) {
        Ok(config) => {
            let mut warnings: Vec<Warning> = unknown_entries(source)
                .iter()
                .map(|entry| Warning::at(entry.warning(), entry.position(source)))
                .collect();
            warnings.extend(
                config
                    .flags
                    .validate()
                    .into_iter()
                    .map(|warning| Warning::at(format!("flags.{warning}"), None)),
            );
            CheckOutcome::Ok {
                warnings,
                flags: FLAGS_KEYS.len(),
                modules: config.layout.len(),
            }
        }
        Err(error) => {
            let message = error.to_string();
            let (line, column) = reported_position(&message).unwrap_or((1, 1));
            let offset = offset_of(source, line, column);
            CheckOutcome::Failed {
                line,
                column,
                key: key_at(source, offset).map(|site| site.path),
                hint: hint_for(&message).to_string(),
                message: strip_position(&message),
            }
        }
    }
}

fn reported_position(message: &str) -> Option<(usize, usize)> {
    let (_, rest) = message.rsplit_once("at line ")?;
    let (line, rest) = rest.split_once(" column ")?;
    let column: String = rest.chars().take_while(char::is_ascii_digit).collect();
    Some((line.parse().ok()?, column.parse().ok()?))
}

fn strip_position(message: &str) -> String {
    match message.rsplit_once(" at line ") {
        Some((head, _)) => head.to_string(),
        None => message.to_string(),
    }
}

/// A short, actionable hint derived from the parser message.
pub fn hint_for(message: &str) -> &'static str {
    if message.contains("expected bool") {
        "write `true` or `false` without quotes"
    } else if message.contains("expected string") {
        "wrap the value in double quotes"
    } else if message.contains("expected integer") || message.contains("expected number") {
        "use an unquoted number, like `4`"
    } else if message.contains("expected array") {
        "use a list, like [\"/\", \"/home\"]"
    } else if message.contains("expected comma") {
        "add a comma after the previous value or entry"
    } else if message.contains("expected colon") {
        "separate the key and value with `:`"
    } else if message.contains("expected object") {
        "use an object, like { \"type\": \"cpu\" }"
    } else if message.contains("EOF") || message.contains("unexpected end") {
        "a `{`, `[`, or quote is left unclosed"
    } else if message.to_ascii_lowercase().contains("key") {
        "quote object keys, like \"flags\": { ... }"
    } else {
        "compare against `infors config show` and `infors config schema`"
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::settings::Flags;

    #[test]
    fn root_key_list_matches_struct_fields() {
        let value = serde_json::to_value(crate::config::default_config()).expect("serialize");
        let Value::Object(map) = value else {
            panic!("config must serialize to an object");
        };
        let mut fields: Vec<&str> = map.keys().map(String::as_str).collect();
        // `layout` is accepted as an alias but serialized as `modules`.
        let mut known: Vec<&str> = ROOT_KEYS
            .iter()
            .copied()
            .filter(|key| *key != "layout")
            .collect();
        fields.sort_unstable();
        known.sort_unstable();
        assert_eq!(fields, known);
    }

    #[test]
    fn bundled_default_config_is_warning_free() {
        let outcome = check(crate::config::defaults::DEFAULT_CONFIG);
        match outcome {
            CheckOutcome::Ok { warnings, .. } => assert!(warnings.is_empty(), "{warnings:?}"),
            other => panic!("bundled config must parse, got {other:?}"),
        }
    }

    #[test]
    fn flags_key_list_matches_struct_fields() {
        let value = serde_json::to_value(Flags::default()).expect("flags serialize");
        let Value::Object(map) = value else {
            panic!("flags must serialize to an object");
        };
        let mut fields: Vec<&str> = map.keys().map(String::as_str).collect();
        let mut known: Vec<&str> = FLAGS_KEYS.to_vec();
        fields.sort_unstable();
        known.sort_unstable();
        assert_eq!(fields, known);
    }

    #[test]
    fn suggests_near_miss_flag_key() {
        let found = unknown_entries("{ flags: { memmory_unit: \"gib\" } }");
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].path, "flags");
        assert_eq!(found[0].suggestion.as_deref(), Some("memory_unit"));
        assert!(found[0].warning().contains("did you mean \"memory_unit\""));
    }

    #[test]
    fn ignores_known_keys_including_comments() {
        let source = r#"{
            // a comment
            "$schema": "x",
            "flags": { "memory_unit": "gib" },
            "modules": [ "break", { "type": "cpu", "key": "CPU" } ]
        }"#;
        assert!(unknown_entries(source).is_empty());
    }

    #[test]
    fn reports_unknown_module_without_suggestion_for_nonsense() {
        let source = r#"{ "modules": [ { "type": "cpuf" }, { "type": "zzzzzzzz" } ] }"#;
        let found = unknown_entries(source);
        assert_eq!(found.len(), 2);
        assert_eq!(found[0].path, "modules[0]");
        assert_eq!(found[0].suggestion.as_deref(), Some("cpu"));
        assert_eq!(found[1].suggestion, None);
        assert!(found[0].warning().starts_with("unknown module"));
    }

    #[test]
    fn reports_unknown_logo_and_padding_keys() {
        let source = r#"{ "logo": { "sourc": "x", "padding": { "lft": 2 } } }"#;
        let found = unknown_entries(source);
        let paths: Vec<&str> = found.iter().map(|entry| entry.path.as_str()).collect();
        assert_eq!(paths, vec!["logo", "logo.padding"]);
        assert_eq!(found[0].suggestion.as_deref(), Some("source"));
        assert_eq!(found[1].suggestion.as_deref(), Some("left"));
    }

    #[test]
    fn unknown_module_names_never_match_pseudo_entries() {
        let source = r#"{ "modules": [ "break", { "type": "custom", "format": "x" } ] }"#;
        assert!(unknown_entries(source).is_empty());
    }

    #[test]
    fn check_accepts_valid_config() {
        let source = r#"{ "flags": { "cpu_brand": false }, "modules": [ { "type": "cpu" } ] }"#;
        match check(source) {
            CheckOutcome::Ok {
                warnings, modules, ..
            } => {
                assert!(warnings.is_empty());
                assert_eq!(modules, 1);
            }
            other => panic!("expected Ok, got {other:?}"),
        }
    }

    #[test]
    fn check_reports_syntax_error_with_line_column_and_key() {
        let source = "{\n  \"flags\": {\n    \"cpu_brand\": 1\n  }\n}\n";
        match check(source) {
            CheckOutcome::Failed {
                line,
                column,
                key,
                hint,
                ..
            } => {
                assert_eq!(line, 3);
                assert!(column > 1);
                assert_eq!(key.as_deref(), Some("flags.cpu_brand"));
                assert!(hint.contains("true"));
            }
            other => panic!("expected Failed, got {other:?}"),
        }
    }

    #[test]
    fn check_surfaces_unknown_keys_as_warnings() {
        let source = "{ flags: { memory_unit: \"gib\", memmory_unit: \"kib\" } }";
        match check(source) {
            CheckOutcome::Ok { warnings, .. } => {
                assert_eq!(warnings.len(), 1);
                assert!(warnings[0].message.contains("memmory_unit"));
                assert_eq!(warnings[0].line, Some(1));
                assert_eq!(warnings[0].column, Some(32));
            }
            other => panic!("expected Ok, got {other:?}"),
        }
    }

    #[test]
    fn key_sites_track_nested_paths() {
        let source = "\n{\n  \"flags\": {\n    \"memory_unit\": \"gib\"\n  },\n  \"modules\": [\n    { \"type\": \"cpu\" }\n  ]\n}\n";
        let paths: Vec<String> = key_sites(source)
            .into_iter()
            .map(|site| site.path)
            .collect();
        assert_eq!(
            paths,
            vec!["flags", "flags.memory_unit", "modules", "modules[0].type"]
        );
    }

    #[test]
    fn key_sites_index_each_array_element_once() {
        let source = r#"{ "modules": [ { "type": "cpu" }, { "type": "memory", "typo": true } ] }"#;
        let paths: Vec<String> = key_sites(source)
            .into_iter()
            .map(|site| site.path)
            .collect();
        assert_eq!(
            paths,
            vec![
                "modules",
                "modules[0].type",
                "modules[1].type",
                "modules[1].typo"
            ]
        );
    }

    #[test]
    fn second_array_entry_warnings_carry_a_position() {
        let source = "{\n  \"modules\": [\n    { \"type\": \"cpu\" },\n    { \"type\": \"memory\", \"typo\": true }\n  ]\n}";
        let found = unknown_entries(source);
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].path, "modules[1]");
        assert_eq!(found[0].position(source), Some((4, 25)));
    }

    #[test]
    fn attributes_a_missing_comma_to_the_following_key() {
        let source = "{\n  \"flags\": { \"cpu_brand\": true }\n  \"layout\": []\n}\n";
        match check(source) {
            CheckOutcome::Failed { line, key, .. } => {
                assert_eq!(line, 3);
                assert_eq!(key.as_deref(), Some("layout"));
            }
            other => panic!("expected Failed, got {other:?}"),
        }
    }

    #[test]
    fn key_at_attributes_inner_offsets() {
        let source = "{\n \"flags\": {\n  \"cpu_brand\": 1\n }\n}";
        let offset = source.find(": 1").expect("value present") + 2;
        assert_eq!(
            key_at(source, offset).map(|site| site.path),
            Some("flags.cpu_brand".into())
        );
    }

    #[test]
    fn line_column_and_offset_round_trip() {
        let source = "a\nbc\nd";
        assert_eq!(line_column(source, 2), (2, 1));
        assert_eq!(line_column(source, 3), (2, 2));
        assert_eq!(offset_of(source, 2, 2), 3);
    }

    #[test]
    fn suggest_is_quiet_for_unrelated_names() {
        assert_eq!(suggest("completely_different", FLAGS_KEYS), None);
        assert_eq!(
            suggest("cpu_brend", FLAGS_KEYS).as_deref(),
            Some("cpu_brand")
        );
        assert_eq!(
            suggest("disk_path", FLAGS_KEYS).as_deref(),
            Some("disk_paths")
        );
    }
}
