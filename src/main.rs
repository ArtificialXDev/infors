mod ansi;
mod cache;
mod cli;
mod config;
mod core;
mod modules;
#[cfg(test)]
mod test_utils;

use core::Core;
use modules::{
    helper::{CliOverrides, handle_args},
    utils::colorize_text,
};
use std::{
    collections::HashSet,
    io::{self, IsTerminal, Read},
};
use unicode_width::UnicodeWidthStr;

/// Restores the default `SIGPIPE` behavior so `infors | head` exits quietly
/// instead of panicking when the reader closes the pipe.
#[cfg(unix)]
fn restore_sigpipe() {
    // SAFETY: resetting a signal disposition to the default handler is safe.
    unsafe {
        libc::signal(libc::SIGPIPE, libc::SIG_DFL);
    }
}

#[cfg(not(unix))]
fn restore_sigpipe() {}

fn main() {
    restore_sigpipe();

    let mut args = std::env::args();
    args.next(); // skip binary name

    let overrides = match handle_args(args) {
        Ok(map) => map,
        Err(code) => std::process::exit(code),
    };

    if !overrides.use_defaults && overrides.config_path.is_none() {
        let results = config::ensure_config_files_exist();
        for (file, created) in results {
            if created {
                println!("✅ Created missing config: {file}");
            }
        }
    }

    let mut pipe_input = String::new();
    if !io::stdin().is_terminal() {
        io::stdin()
            .read_to_string(&mut pipe_input)
            .expect("Failed to read from stdin");
    }

    let config = if overrides.use_defaults {
        config::default_config()
    } else {
        match config::load_config_at(overrides.config_path.as_deref()) {
            Ok(cfg) => cfg,
            Err(err) => {
                eprintln!("{err}");
                std::process::exit(1);
            }
        }
    };

    let user_themes = modules::theme::load_user_themes();
    for warning in user_themes.warnings() {
        eprintln!("⚠️ {warning}");
    }

    let resolved_theme = match modules::theme::resolve(
        overrides.theme.as_deref(),
        config.theme.as_deref(),
        overrides.no_theme,
        &user_themes,
    ) {
        Ok(resolved) => resolved,
        Err(err) => {
            eprintln!("❌ {err}");
            std::process::exit(1);
        }
    };
    for warning in &resolved_theme.warnings {
        eprintln!("⚠️ {warning}");
    }

    let mut flags = config.flags.clone();
    let mut layout = if config.layout.is_empty() {
        config::default_layout()
    } else {
        config.layout.clone()
    };

    if let Err(err) = apply_flag_overrides(&mut flags, &overrides) {
        eprintln!("{err}");
        std::process::exit(1);
    }

    if let Some(module_names) = &overrides.modules {
        layout = module_names
            .iter()
            .map(|name| {
                config::settings::LayoutItem::Module(config::settings::ModuleEntry {
                    module_type: Some(name.clone()),
                    ..Default::default()
                })
            })
            .collect();
    }

    apply_layout_overrides(&mut layout, &overrides);

    let logo_config = config.logo.clone().unwrap_or_default();
    let cache_config = cache::CacheConfig::from_config(
        &config.cache,
        overrides.no_cache,
        overrides.refresh,
        overrides.cache_dir.as_deref(),
    );
    let mut core = Core::new_with(flags, layout)
        .with_logo(logo_config.clone())
        .with_cache(cache_config)
        .with_timing(overrides.timing)
        .with_theme(resolved_theme.theme);

    if overrides.donut {
        let (ascii, colors) = core.get_ascii_and_colors();
        let logo = if pipe_input.trim().is_empty() {
            ascii.as_str()
        } else {
            pipe_input.as_str()
        };
        modules::donut::run(logo, &colors, !overrides.no_color);
        // The donut only paints in an interactive, color-enabled session; a piped
        // or NO_COLOR run prints a single plain frame, so it gets no reset byte.
        if !overrides.no_color
            && std::env::var_os("NO_COLOR").is_none()
            && io::stdout().is_terminal()
            && resolved_theme.theme.palette.is_some()
        {
            print!("\x1b[0m");
        }
        return;
    }

    if overrides.json {
        match core.get_json() {
            Ok(json) => println!("{json}"),
            Err(err) => {
                eprintln!("{err}");
                std::process::exit(1);
            }
        }
        return;
    }

    let info_layout = core.get_info_layout();
    let (ascii, colors) = core.get_ascii_and_colors();

    let no_color = overrides.no_color || std::env::var_os("NO_COLOR").is_some();
    let plain = |text: String| {
        if no_color { ansi::strip(&text) } else { text }
    };

    let logo = if pipe_input.trim().is_empty() {
        ascii
    } else {
        pipe_input
    };

    print_ascii_and_info(
        &plain(colorize_text(logo, &colors)),
        &plain(colorize_text(info_layout, &colors))
            .lines()
            .map(|l| l.to_string())
            .collect::<Vec<_>>(),
        &logo_config.padding,
    );

    // Themed values end each line with a foreground color, so hand the
    // terminal back its defaults before the shell prints its prompt.
    if !no_color && resolved_theme.theme.palette.is_some() {
        print!("\x1b[0m");
    }
}

/// Prints the ASCII art block and info lines side-by-side.
///
/// Rows are zipped so the logo and the information column never overwrite
/// each other: each line prints the ASCII row padded to the widest visible
/// ASCII width, then the matching info line. This also produces clean
/// sequential output when redirected to a file or pipe.
fn print_ascii_and_info(
    ascii: &str,
    info_lines: &[String],
    padding: &config::settings::LogoPadding,
) {
    for _ in 0..padding.top {
        println!();
    }

    let indent = " ".repeat(padding.left);
    let ascii_lines: Vec<String> = ascii
        .lines()
        .map(|line| format!("{indent}{line}"))
        .collect();

    let visible_width = |line: &str| UnicodeWidthStr::width(ansi::strip(line).as_str());

    let max_ascii_width = ascii_lines
        .iter()
        .map(|line| visible_width(line))
        .max()
        .unwrap_or(0);

    let total_lines = ascii_lines.len().max(info_lines.len());

    for index in 0..total_lines {
        let left = ascii_lines.get(index).map(String::as_str).unwrap_or("");
        let right = info_lines.get(index).map(String::as_str).unwrap_or("");

        if right.is_empty() {
            println!("{left}");
            continue;
        }

        let gap = if max_ascii_width == 0 {
            0
        } else {
            max_ascii_width.saturating_sub(visible_width(left)) + 4 + padding.right
        };
        println!("{left}{:gap$}{right}", "");
    }
}

pub(crate) fn apply_flag_overrides(
    flags: &mut config::settings::Flags,
    overrides: &CliOverrides,
) -> Result<(), String> {
    if let Some(value) = overrides.flags.get("ascii_distro") {
        flags.ascii_distro = value.clone();
    }

    if let Some(value) = overrides.flags.get("ascii_colors") {
        validate_ascii_colors(value)?;
        flags.ascii_colors = value.clone();
    }

    if let Some(value) = overrides.flags.get("custom_ascii_path") {
        let path = value.trim();
        if !path.is_empty()
            && let Err(err) = std::fs::read_to_string(path)
        {
            return Err(format!(
                "Invalid value for --custom_ascii_path: cannot read {path}: {err}"
            ));
        }
        flags.custom_ascii_path = value.clone();
    }

    if let Some(value) = overrides.flags.get("color_blocks") {
        flags.color_blocks = value.clone();
    }

    if let Some(value) = overrides.flags.get("battery_display") {
        let normalized = value.to_ascii_lowercase();
        match normalized.as_str() {
            "off" | "bar" | "infobar" | "barinfo" => {
                flags.battery_display = normalized;
            }
            _ => return Err(format!("Invalid value for --battery-display: {}", value)),
        }
    }

    if let Some(value) = overrides.flags.get("disk_display") {
        let normalized = value.to_ascii_lowercase();
        match normalized.as_str() {
            "info" | "percentage" | "infobar" | "barinfo" | "bar" => {
                flags.disk_display = normalized;
            }
            _ => {
                return Err(format!("Invalid value for --disk-display: {}", value));
            }
        }
    }

    if let Some(value) = overrides.flags.get("disk_subtitle") {
        let normalized = value.to_ascii_lowercase();
        match normalized.as_str() {
            "name" | "dir" | "none" | "mount" => {
                flags.disk_subtitle = normalized;
            }
            _ => {
                return Err(format!("Invalid value for --disk-subtitle: {}", value));
            }
        }
    }

    if let Some(value) = overrides.flags.get("disk_paths") {
        flags.disk_paths = value
            .split(',')
            .map(str::trim)
            .filter(|path| !path.is_empty())
            .map(str::to_string)
            .collect();
    }

    if let Some(value) = overrides.flags.get("memory_unit") {
        let normalized = value.to_ascii_lowercase();
        match normalized.as_str() {
            "kib" | "mib" | "gib" => {
                flags.memory_unit = normalized;
            }
            _ => {
                return Err(format!("Invalid value for --memory-unit: {}", value));
            }
        }
    }

    if let Some(value) = overrides.flags.get("package_managers") {
        let normalized = value.to_ascii_lowercase();
        match normalized.as_str() {
            "off" | "on" | "tiny" => flags.package_managers = normalized,
            _ => {
                return Err(format!("Invalid value for --packages: {}", value));
            }
        }
    }

    if let Some(value) = overrides.flags.get("uptime_shorthand") {
        let normalized = value.to_ascii_lowercase();
        match normalized.as_str() {
            "full" | "tiny" | "seconds" => flags.uptime_shorthand = normalized,
            _ => {
                return Err(format!("Invalid value for --uptime: {}", value));
            }
        }
    }

    if let Some(value) = overrides.flags.get("os_age_shorthand") {
        let normalized = value.to_ascii_lowercase();
        match normalized.as_str() {
            "full" | "tiny" | "seconds" => flags.os_age_shorthand = normalized,
            _ => {
                return Err(format!("Invalid value for --os-age: {}", value));
            }
        }
    }

    if let Some(value) = overrides.flags.get("distro_display") {
        let normalized = value.to_ascii_lowercase();
        match normalized.as_str() {
            "name"
            | "name_version"
            | "name_arch"
            | "name_model"
            | "name_model_version"
            | "name_model_arch"
            | "name_model_version_arch" => flags.distro_display = normalized,
            _ => {
                return Err(format!("Invalid value for --distro-display: {}", value));
            }
        }
    }

    if let Some(value) = overrides.flags.get("cpu_temp") {
        let normalized = value.to_ascii_lowercase();
        match normalized.as_str() {
            "c" | "celsius" => {
                flags.cpu_temp = 'C';
                flags.cpu_show_temp = true;
            }
            "f" | "fahrenheit" => {
                flags.cpu_temp = 'F';
                flags.cpu_show_temp = true;
            }
            "off" | "none" => {
                flags.cpu_show_temp = false;
            }
            _ => {
                return Err(format!("Invalid value for --cpu-temp-unit: {}", value));
            }
        }
    }

    apply_bool_override(flags, overrides, "memory_percent", |f, v| {
        f.memory_percent = v
    })?;
    apply_bool_override(flags, overrides, "cpu_show_temp", |f, v| {
        f.cpu_show_temp = v
    })?;
    apply_bool_override(flags, overrides, "cpu_speed", |f, v| f.cpu_speed = v)?;
    apply_bool_override(flags, overrides, "cpu_frequency", |f, v| {
        f.cpu_frequency = v
    })?;
    apply_bool_override(flags, overrides, "cpu_cores", |f, v| f.cpu_cores = v)?;
    apply_bool_override(flags, overrides, "cpu_brand", |f, v| f.cpu_brand = v)?;
    apply_bool_override(flags, overrides, "shell_path", |f, v| f.shell_path = v)?;
    apply_bool_override(flags, overrides, "shell_version", |f, v| {
        f.shell_version = v
    })?;
    apply_bool_override(flags, overrides, "refresh_rate", |f, v| f.refresh_rate = v)?;
    apply_bool_override(flags, overrides, "de_version", |f, v| f.de_version = v)?;

    Ok(())
}

fn validate_ascii_colors(value: &str) -> Result<(), String> {
    let trimmed = value.trim();
    if trimmed.is_empty() || trimmed == "distro" {
        return Ok(());
    }

    let parts: Vec<&str> = trimmed.split(',').map(str::trim).collect();
    let numeric = parts
        .iter()
        .filter(|part| part.parse::<u8>().is_ok())
        .count();
    if numeric == 0 {
        return Ok(());
    }
    if numeric != parts.len() {
        return Err(format!(
            "Invalid value for --ascii_colors: {value} (expected a distro name or comma-separated indices 0-15)"
        ));
    }
    for part in parts {
        let index: u8 = part
            .parse()
            .map_err(|_| format!("Invalid value for --ascii_colors: {value}"))?;
        if index > 15 {
            return Err(format!(
                "Invalid value for --ascii_colors: {value} (index {index} is outside 0-15)"
            ));
        }
    }
    Ok(())
}

fn apply_bool_override<F>(
    flags: &mut config::settings::Flags,
    overrides: &CliOverrides,
    key: &str,
    mut apply: F,
) -> Result<(), String>
where
    F: FnMut(&mut config::settings::Flags, bool),
{
    if let Some(value) = overrides.flags.get(key) {
        match value.as_str() {
            "true" => apply(flags, true),
            "false" => apply(flags, false),
            _ => return Err(format!("Invalid boolean value for {key}: {value}")),
        }
    }
    Ok(())
}

pub(crate) fn apply_layout_overrides(
    layout: &mut Vec<config::settings::LayoutItem>,
    overrides: &CliOverrides,
) {
    if let Some(only_modules) = &overrides.only_modules {
        let allowed: HashSet<String> = only_modules
            .iter()
            .map(|name| normalize_module_name(name))
            .filter(|name| !name.is_empty())
            .collect();

        if !allowed.is_empty() {
            *layout = layout
                .iter()
                .filter(|item| {
                    layout_item_key(item)
                        .map(|key| allowed.contains(&key))
                        .unwrap_or(false)
                })
                .cloned()
                .collect();
        }
    }

    if !overrides.hide_modules.is_empty() {
        let disallowed: HashSet<String> = overrides
            .hide_modules
            .iter()
            .map(|name| normalize_module_name(name))
            .filter(|name| !name.is_empty())
            .collect();

        if !disallowed.is_empty() {
            *layout = layout
                .iter()
                .filter(|item| {
                    !layout_item_key(item)
                        .map(|key| disallowed.contains(&key))
                        .unwrap_or(false)
                })
                .cloned()
                .collect();
        }
    }
}

fn normalize_module_name(name: &str) -> String {
    name.trim().to_ascii_lowercase().replace('-', "_")
}

fn layout_item_key(item: &config::settings::LayoutItem) -> Option<String> {
    match item {
        config::settings::LayoutItem::Break(value) => value
            .eq_ignore_ascii_case("break")
            .then(|| "break".to_string()),
        config::settings::LayoutItem::Module(module) => {
            module.field_name().map(normalize_module_name)
        }
    }
}
