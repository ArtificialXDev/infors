use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Describes a single entry in the `modules` array.
/// Entries are either literal strings (used for `break`) or objects describing a module.
#[derive(Debug, Deserialize, Serialize, Clone)]
#[serde(untagged)]
pub enum LayoutItem {
    /// Matches the literal string "break" (case insensitive) to insert a blank line.
    Break(String),
    /// A normal module configuration entry.
    Module(ModuleEntry),
}

/// Fine-grained configuration for how each block is displayed.
/// Most fields correspond to a feature or formatting option.
#[derive(Debug, Deserialize, Serialize, Clone, PartialEq)]
#[serde(default)]
pub struct Flags {
    pub ascii_distro: String, // Which distro's ASCII art to use ("auto" or a specific name)
    pub ascii_colors: String, // Which color palette to use ("distro", or a comma-separated list of color indices)
    pub battery_display: String, // Battery display mode ("off", "bar", "infobar", "barinfo")
    pub color_blocks: String, // String to use for color blocks (e.g., "███")
    pub cpu_brand: bool,      // Show CPU brand prefix (true/false)
    pub cpu_cores: bool,      // Show CPU core count (true/false)
    pub cpu_frequency: bool,  // Show CPU frequency (true/false)
    pub cpu_speed: bool,      // Show CPU speed (true/false)
    pub cpu_temp: char,       // Temperature unit ('C', 'F', or 'off')
    pub cpu_show_temp: bool,  // Show CPU temperature (true/false)
    pub custom_ascii_path: String, // Path to custom ASCII art file
    pub de_version: bool,     // Show DE version (true/false)
    pub distro_display: String, // Distro display format (see DistroDisplay enum)
    pub disk_display: String, // Disk display format (see DiskDisplay enum)
    pub disk_subtitle: String, // Disk subtitle format (see DiskSubtitle enum)
    pub disk_paths: Vec<String>, // Mount points to report (empty = every real mount)
    pub memory_percent: bool, // Show memory usage as percentage (true/false)
    pub memory_unit: String,  // Memory unit ("kib", "mib", "gib")
    pub package_managers: String, // Package manager display (see PackageShorthand enum)
    pub refresh_rate: bool,   // Show display refresh rate (true/false)
    pub shell_path: bool,     // Show full shell path (true/false)
    pub shell_version: bool,  // Show shell version (true/false)
    pub uptime_shorthand: String, // Uptime display format (see UptimeShorthand enum)
    pub os_age_shorthand: String, // Uptime display format (see OsAgeShorthand enum)
}

/// Root configuration structure that mirrors the JSONC config file.
/// Missing sections fall back to their type defaults so that
/// users can keep only the keys they care about.
#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct Config {
    #[serde(default, rename = "$schema")]
    #[allow(dead_code)]
    pub schema: Option<String>,
    /// Bundled color theme applied to labels, values and the ASCII palette.
    #[serde(default)]
    pub theme: Option<String>,
    #[serde(default)]
    #[allow(dead_code)]
    pub logo: Option<Logo>,
    #[serde(default)]
    pub flags: Flags,
    #[serde(default)]
    pub cache: CacheSection,
    #[serde(default, rename = "modules", alias = "layout")]
    pub layout: Vec<LayoutItem>,
}

/// The default size cap for the whole cache directory (1 MiB).
pub const DEFAULT_MAX_BYTES: u64 = 1_048_576;

/// The optional `cache` block: on-disk caching for slow collectors.
///
/// `ttl_seconds` only accepts the collectors that support caching; unknown
/// names are ignored so a config written for a newer version stays valid.
#[derive(Debug, Deserialize, Serialize, Clone)]
#[serde(default)]
pub struct CacheSection {
    pub enabled: bool,
    pub ttl_seconds: HashMap<String, u64>,
    pub dir: Option<String>,
    pub max_bytes: u64,
}

impl Default for CacheSection {
    fn default() -> Self {
        Self {
            enabled: true,
            ttl_seconds: HashMap::new(),
            dir: None,
            max_bytes: DEFAULT_MAX_BYTES,
        }
    }
}

/// The optional `logo` block: custom ASCII art source and spacing.
#[derive(Debug, Deserialize, Serialize, Clone, Default)]
pub struct Logo {
    #[serde(rename = "type", default, skip_serializing_if = "Option::is_none")]
    pub logo_type: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source: Option<String>,
    #[serde(default)]
    pub padding: LogoPadding,
}

/// Padding applied around the ASCII logo.
#[derive(Debug, Deserialize, Serialize, Clone, Default)]
pub struct LogoPadding {
    #[serde(default)]
    pub top: usize,
    #[serde(default)]
    pub right: usize,
    #[serde(default)]
    pub left: usize,
}

/// Configuration for an individual info module.
#[derive(Debug, Deserialize, Serialize, Clone, Default)]
pub struct ModuleEntry {
    #[serde(rename = "type", default, skip_serializing_if = "Option::is_none")]
    pub module_type: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub key: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub field: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub format: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
}

impl ModuleEntry {
    /// Returns the resolved field identifier used for data lookups.
    pub fn field_name(&self) -> Option<&str> {
        self.module_type
            .as_deref()
            .or(self.field.as_deref())
            .map(str::trim)
            .filter(|value| !value.is_empty())
    }

    /// Returns the label to render for this module, if any.
    pub fn label(&self) -> Option<&str> {
        self.key.as_deref().or(self.label.as_deref())
    }

    /// Returns true when the module is a custom text block.
    pub fn is_custom(&self) -> bool {
        self.field_name()
            .map(|field| field.eq_ignore_ascii_case("custom"))
            .unwrap_or(false)
    }
}

impl Default for Flags {
    fn default() -> Self {
        Self {
            ascii_distro: "auto".into(),
            ascii_colors: "distro".into(),
            custom_ascii_path: String::new(),
            battery_display: "off".into(),
            color_blocks: "●".into(),
            cpu_brand: true,
            cpu_cores: true,
            cpu_frequency: true,
            cpu_speed: true,
            cpu_temp: 'C',
            cpu_show_temp: false,
            de_version: true,
            distro_display: "name".into(),
            disk_display: "info".into(),
            disk_subtitle: "dir".into(),
            disk_paths: Vec::new(),
            memory_percent: true,
            memory_unit: "mib".into(),
            package_managers: "tiny".into(),
            refresh_rate: true,
            shell_path: false,
            shell_version: true,
            uptime_shorthand: "tiny".into(),
            os_age_shorthand: "tiny".into(),
        }
    }
}

impl Flags {
    /// Checks enum-like string values and returns human-readable warnings.
    pub fn validate(&self) -> Vec<String> {
        let checks: [(&str, &str, &[&str]); 8] = [
            (
                "battery_display",
                &self.battery_display,
                &["off", "bar", "infobar", "barinfo"],
            ),
            (
                "disk_display",
                &self.disk_display,
                &["info", "percentage", "infobar", "barinfo", "bar"],
            ),
            (
                "disk_subtitle",
                &self.disk_subtitle,
                &["name", "dir", "none", "mount"],
            ),
            ("memory_unit", &self.memory_unit, &["kib", "mib", "gib"]),
            (
                "package_managers",
                &self.package_managers,
                &["off", "on", "tiny"],
            ),
            (
                "uptime_shorthand",
                &self.uptime_shorthand,
                &["full", "tiny", "seconds"],
            ),
            (
                "os_age_shorthand",
                &self.os_age_shorthand,
                &["full", "tiny", "seconds"],
            ),
            (
                "distro_display",
                &self.distro_display,
                &[
                    "name",
                    "name_version",
                    "name_arch",
                    "name_model",
                    "name_model_version",
                    "name_model_arch",
                    "name_model_version_arch",
                ],
            ),
        ];

        let mut warnings = Vec::new();
        for (key, value, allowed) in checks {
            if !value.is_empty() && !allowed.contains(&value) {
                warnings.push(format!(
                    "{key}: unknown value \"{value}\" (expected one of: {})",
                    allowed.join(", ")
                ));
            }
        }
        warnings
    }
}

// impl Default for Toggles {
//     fn default() -> Self {
//         Self {
//             show_titles: true,
//             show_os: true,
//             show_distro: true,
//             show_model: true,
//             show_uptime: true,
//             show_packages: true,
//             show_shell: true,
//             show_wm: true,
//             show_de: true,
//             show_kernel: true,
//             show_cpu: true,
//             show_gpu: true,
//             show_memory: true,
//             show_song: true,
//             show_resolution: true,
//             show_theme: true,
//             show_disks: true,
//             show_battery: true,
//             show_terminal_colors: true,
//         }
//     }
// }
