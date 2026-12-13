pub mod cli;
pub mod defaults;
pub mod diagnostics;
pub mod settings;

use self::{
    defaults::DEFAULT_CONFIG,
    settings::{Config, LayoutItem},
};
use dirs::config_dir;
use std::io::Write;
use std::path::PathBuf;
use std::{
    collections::HashMap,
    fs::{self, File},
};

/// Loads the unified configuration from `config.jsonc`.
fn load_config() -> Result<Config, String> {
    let path = config_file("config.jsonc");
    let data = fs::read_to_string(&path)
        .map_err(|err| format!("Failed to read config at {}: {}", path.display(), err))?;
    load_config_from_str(&data)
}

/// The JSON Schema bundled with the binary, mirrored from `schema.json`.
pub const SCHEMA_JSON: &str = include_str!("../../schema.json");

/// Where the schema is published, used as the default `$schema` value.
pub const SCHEMA_URL: &str =
    "https://raw.githubusercontent.com/Unanimous-Inc/infors/main/schema.json";

fn load_config_from_str(data: &str) -> Result<Config, String> {
    let config: Config =
        json5::from_str(data).map_err(|err| format!("Invalid JSONC in config: {err}"))?;

    for warning in config.flags.validate() {
        eprintln!("⚠️ Config: {warning}");
    }

    for entry in diagnostics::unknown_entries(data) {
        eprintln!("⚠️ Config: {}", entry.warning());
    }

    Ok(config)
}

/// Returns the config file that the current invocation reads.
///
/// `--config <path>` wins; otherwise the platform config directory is used.
pub fn active_config_path(custom: Option<&str>) -> PathBuf {
    match custom {
        Some(path) => PathBuf::from(path),
        None => config_file("config.jsonc"),
    }
}

/// Writes the bundled default config, overwriting only when `force` is set.
///
/// Returns `Ok(true)` when the file was written and `Ok(false)` when an
/// existing config was kept.
pub fn write_default_config(force: bool) -> std::io::Result<bool> {
    let path = config_file("config.jsonc");
    if path.exists() && !force {
        return Ok(false);
    }
    save_to_config_file("config.jsonc", DEFAULT_CONFIG)?;
    Ok(true)
}

/// Loads configuration from a custom path when provided.
pub fn load_config_at(path: Option<&str>) -> Result<Config, String> {
    match path {
        Some(custom_path) => {
            let data = fs::read_to_string(custom_path)
                .map_err(|err| format!("Failed to read config at {}: {}", custom_path, err))?;
            load_config_from_str(&data)
        }
        None => load_config(),
    }
}

/// Returns the built-in default configuration.
pub fn default_config() -> Config {
    load_config_from_str(DEFAULT_CONFIG).expect("bundled default config must be valid")
}

/// Returns the built-in default layout section.
pub fn default_layout() -> Vec<LayoutItem> {
    default_config().layout
}

/// Generates the default unified configuration file.
///
/// Writes `config.jsonc` with the default contents. Returns a map with the filename
/// and whether the operation succeeded, matching the previous multi-file API.
pub fn generate_config_files() -> HashMap<String, bool> {
    let mut results = HashMap::new();

    let result = save_to_config_file("config.jsonc", DEFAULT_CONFIG).is_ok();
    results.insert("config.jsonc".to_string(), result);

    results
}

/// Saves the provided content to a configuration file with the specified file name.
///
/// The function ensures that the directory for the file exists, creating it if necessary.
/// It then writes the content to the file, overwriting any existing content.
///
/// # Arguments
///
/// * `file_name` - A string slice that holds the name of the file to be created or overwritten.
/// * `content` - A string slice containing the content to write to the file.
///
/// # Returns
///
/// A `Result` which is:
///
/// * `Ok(())` if the operation is successful.
/// * `Err` if an error occurs during directory creation or file writing.
fn save_to_config_file(file_name: &str, content: &str) -> std::io::Result<()> {
    let path = config_file(file_name);

    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }

    let mut file = File::create(&path)?;
    file.write_all(content.as_bytes())?;

    Ok(())
}

/// Deletes the generated configuration file.
///
/// This function is used in the `--clean-config` flag, and it removes the default config file.
/// It returns a HashMap where the key is the config file name and the value indicates
/// whether the file was deleted.
pub fn delete_config_files() -> HashMap<String, bool> {
    let mut results = HashMap::new();

    let file = "config.jsonc";
    let result = delete_config_file(file).is_ok();
    results.insert(file.to_string(), result);

    results
}

/// Deletes the given configuration file, returning an error if the operation fails.
///
/// This function is used by `delete_config_files` to remove the generated configuration.
/// It does not report an error if the file does not exist.
fn delete_config_file(file_name: &str) -> std::io::Result<()> {
    let path = config_file(file_name);

    if path.exists() {
        std::fs::remove_file(path)?;
    }

    Ok(())
}

/// Returns a `PathBuf` for the configuration file with the given `name`.
///
/// If `XDG_CONFIG_HOME` is set, the function will return a path in that directory.
/// If `XDG_CONFIG_HOME` is not set, the function will return a path in the current directory.
///
/// The returned path will have the "infors" directory as its parent, and the given `name` as its file name.
pub(crate) fn config_file(name: &str) -> PathBuf {
    config_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("infors")
        .join(name)
}

/// Ensures that the configuration file exists.
///
/// This function creates the `infors` directory and the config file if they do not exist.
/// It will not overwrite an existing config file.
///
/// Returns a `HashMap` where the key is the config file name and the value indicates
/// whether the file was created.
pub fn ensure_config_files_exist() -> HashMap<String, bool> {
    let mut results = HashMap::new();

    let filename = "config.jsonc";
    let created = ensure_config_file_exists(filename, DEFAULT_CONFIG).unwrap_or(false);
    results.insert(filename.to_string(), created);

    results
}

/// Ensures that the configuration file with the given `file_name` exists.
///
/// If the file does not exist, the function will create it with the given `default_content`.
/// If the file already exists, the function will return `false` without modifying it.
///
/// # Returns
///
/// A `Result` which is `Ok(true)` if the file was created, or `Ok(false)` if the file already existed.
/// If an error occurs while attempting to create the file, the function will return `Err`.
fn ensure_config_file_exists(file_name: &str, default_content: &str) -> std::io::Result<bool> {
    let path = config_file(file_name);

    if path.exists() {
        return Ok(false); // Already exists
    }

    save_to_config_file(file_name, default_content)?;
    Ok(true) // Created
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::settings::Flags;

    #[test]
    fn shipped_config_matches_flags_default() {
        assert_eq!(default_config().flags, Flags::default());
    }

    #[test]
    fn rejects_invalid_jsonc() {
        assert!(load_config_from_str("{ flags: ").is_err());
    }

    /// The bundled layout must speak in semantic roles so a theme can recolor
    /// labels and separators; `${c1}` / `${reset}` literals would pin it to the
    /// ASCII palette (and are still supported in user configs).
    #[test]
    fn bundled_layout_uses_semantic_roles() {
        for item in default_config().layout {
            let LayoutItem::Module(module) = item else {
                continue;
            };
            for value in [
                module.key.as_deref(),
                module.label.as_deref(),
                module.format.as_deref(),
                module.text.as_deref(),
            ]
            .into_iter()
            .flatten()
            {
                assert!(!value.contains("${c1}"), "raw c1 token: {value}");
                assert!(!value.contains("${reset}"), "raw reset token: {value}");
            }
        }
    }

    #[test]
    fn accepts_both_layout_and_modules_keys() {
        let alias = load_config_from_str("{ layout: [ { type: \"cpu\" } ] }").unwrap();
        let canonical = load_config_from_str("{ modules: [ { type: \"cpu\" } ] }").unwrap();
        assert_eq!(alias.layout.len(), 1);
        assert_eq!(canonical.layout.len(), 1);
    }

    #[test]
    fn serializes_the_layout_under_the_modules_key() {
        let value = serde_json::to_value(default_config()).expect("serialize defaults");
        assert!(value.get("modules").is_some());
        assert!(value.get("layout").is_none());
    }

    #[test]
    fn accepts_partial_config_with_defaults() {
        let config = load_config_from_str("{ flags: { memory_unit: \"gib\" } }").unwrap();
        assert_eq!(config.flags.memory_unit, "gib");
        assert_eq!(config.flags.cpu_brand, Flags::default().cpu_brand);
    }
}
