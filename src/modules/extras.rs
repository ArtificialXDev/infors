//! Small, self-contained system facts.
//!
//! Each entry in [`EXTRA_MODULES`] is a tiny read-only collector that can be
//! referenced from the `modules` array in `config.jsonc` by its `name`.
//! Keeping them here avoids duplicating a whole platform module tree for a
//! single value.

use std::process::Command;

/// A pluggable one-line information module.
pub struct ExtraModule {
    /// Name used in the config layout (`{ "type": "local_ip" }`).
    pub name: &'static str,
    /// Default label shown when the config entry has no `key`.
    pub label: &'static str,
    /// Collector returning the rendered value, or `None` when unavailable.
    pub collect: fn() -> Option<String>,
}

/// Every extra module, in the order shown by `--list-modules`.
pub static EXTRA_MODULES: &[ExtraModule] = &[
    ExtraModule {
        name: "swap",
        label: "Swap",
        collect: swap,
    },
    ExtraModule {
        name: "icons",
        label: "Icons",
        collect: icons,
    },
    ExtraModule {
        name: "cursor",
        label: "Cursor",
        collect: cursor,
    },
    ExtraModule {
        name: "wm_theme",
        label: "WM Theme",
        collect: wm_theme,
    },
    ExtraModule {
        name: "local_ip",
        label: "Local IP",
        collect: local_ip,
    },
    ExtraModule {
        name: "terminal",
        label: "Terminal",
        collect: terminal,
    },
    ExtraModule {
        name: "locale",
        label: "Locale",
        collect: locale,
    },
    ExtraModule {
        name: "timezone",
        label: "Timezone",
        collect: timezone,
    },
    ExtraModule {
        name: "board",
        label: "Board",
        collect: board,
    },
    ExtraModule {
        name: "bios",
        label: "BIOS",
        collect: bios,
    },
    ExtraModule {
        name: "boot_mode",
        label: "Boot",
        collect: boot_mode,
    },
    ExtraModule {
        name: "virtualization",
        label: "Virtualization",
        collect: virtualization,
    },
    ExtraModule {
        name: "gpu_driver",
        label: "GPU Driver",
        collect: gpu_driver,
    },
    ExtraModule {
        name: "battery_time",
        label: "Battery Time",
        collect: battery_time,
    },
    ExtraModule {
        name: "dark_mode",
        label: "Color Scheme",
        collect: dark_mode,
    },
    ExtraModule {
        name: "load",
        label: "Load",
        collect: load_average,
    },
    ExtraModule {
        name: "users",
        label: "Users",
        collect: users,
    },
    ExtraModule {
        name: "init",
        label: "Init",
        collect: init,
    },
    ExtraModule {
        name: "display_server",
        label: "Display",
        collect: display_server,
    },
    #[cfg(target_os = "linux")]
    ExtraModule {
        name: "wsl",
        label: "WSL",
        collect: wsl,
    },
    ExtraModule {
        name: "font",
        label: "Font",
        collect: font,
    },
];

/// Extra modules slow enough to be worth caching. Their collector name doubles
/// as the cache key in `crate::cache::CACHEABLE`.
pub static CACHED_EXTRAS: &[&str] = &["wsl"];

/// Looks up an extra module by config name.
pub fn find(name: &str) -> Option<&'static ExtraModule> {
    EXTRA_MODULES.iter().find(|module| module.name == name)
}

/// Windows build behind WSL, e.g. `Windows 11 build 22631 (WSL 2)`.
///
/// Reports nothing outside WSL, so the row is skipped when piped into a layout
/// on a bare-metal Linux host.
#[cfg(target_os = "linux")]
fn wsl() -> Option<String> {
    let info = crate::modules::linux::system::wsl::detect()?;
    Some(info.summary())
}

// ---------------------------------------------------------------------------
// Helpers
// ---------------------------------------------------------------------------

fn read_trimmed(path: &str) -> Option<String> {
    let value = std::fs::read_to_string(path).ok()?;
    let value = value.trim().to_string();
    if value.is_empty() { None } else { Some(value) }
}

fn command(program: &str, args: &[&str]) -> Option<String> {
    let output = Command::new(program).args(args).output().ok()?;
    if !output.status.success() {
        return None;
    }
    let text = String::from_utf8_lossy(&output.stdout).trim().to_string();
    if text.is_empty() { None } else { Some(text) }
}

fn gsettings(schema: &str, key: &str) -> Option<String> {
    let value = command("gsettings", &["get", schema, key])?;
    let value = value.trim().trim_matches('\'').to_string();
    if value.is_empty() || value == "@as []" {
        None
    } else {
        Some(value)
    }
}

fn xfconf(channel: &str, property: &str) -> Option<String> {
    command("xfconf-query", &["-c", channel, "-p", property])
}

/// Formats a byte count using binary units.
pub fn human_size(bytes: u64) -> String {
    const UNITS: [&str; 5] = ["B", "KiB", "MiB", "GiB", "TiB"];

    let mut value = bytes as f64;
    let mut unit = 0;
    while value >= 1024.0 && unit < UNITS.len() - 1 {
        value /= 1024.0;
        unit += 1;
    }

    if unit == 0 {
        format!("{} {}", bytes, UNITS[0])
    } else {
        format!("{:.1} {}", value, UNITS[unit])
    }
}

// ---------------------------------------------------------------------------
// Collectors
// ---------------------------------------------------------------------------

/// Used/total swap from `/proc/meminfo`.
fn swap() -> Option<String> {
    let meminfo = std::fs::read_to_string("/proc/meminfo").ok()?;
    let mut total_kb = 0u64;
    let mut free_kb = 0u64;

    for line in meminfo.lines() {
        if let Some(rest) = line.strip_prefix("SwapTotal:") {
            total_kb = rest.split_whitespace().next()?.parse().ok()?;
        } else if let Some(rest) = line.strip_prefix("SwapFree:") {
            free_kb = rest.split_whitespace().next()?.parse().ok()?;
        }
    }

    if total_kb == 0 {
        return None;
    }

    let used_kb = total_kb.saturating_sub(free_kb);
    Some(format!(
        "{} / {}",
        human_size(used_kb * 1024),
        human_size(total_kb * 1024)
    ))
}

/// Icon theme (GNOME/Xfce settings).
fn icons() -> Option<String> {
    gsettings("org.gnome.desktop.interface", "icon-theme")
        .or_else(|| xfconf("xsettings", "/Net/IconThemeName"))
}

/// Cursor theme (GNOME/Xfce settings).
fn cursor() -> Option<String> {
    gsettings("org.gnome.desktop.interface", "cursor-theme")
        .or_else(|| xfconf("xsettings", "/Gtk/CursorThemeName"))
}

/// Window manager theme.
fn wm_theme() -> Option<String> {
    gsettings("org.gnome.desktop.wm.preferences", "theme")
        .or_else(|| xfconf("xsettings", "/Net/ThemeName"))
}

/// Primary local IPv4 address.
fn local_ip() -> Option<String> {
    if let Some(route) = command("ip", &["route", "get", "1.1.1.1"]) {
        let tokens: Vec<&str> = route.split_whitespace().collect();
        if let Some(index) = tokens.iter().position(|token| *token == "src")
            && let Some(address) = tokens.get(index + 1)
        {
            return Some((*address).to_string());
        }
    }

    if let Some(addresses) = command("hostname", &["-I"])
        && let Some(first) = addresses.split_whitespace().next()
    {
        return Some(first.to_string());
    }

    if cfg!(windows) {
        let output = command("ipconfig", &[])?;
        for line in output.lines() {
            if let Some(position) = line.find("IPv4")
                && let Some(address) = line[position..].split(':').nth(1)
            {
                let address = address.trim();
                if !address.is_empty() {
                    return Some(address.to_string());
                }
            }
        }
    }

    None
}

/// Terminal emulator name and version when known.
fn terminal() -> Option<String> {
    if std::env::var_os("WT_SESSION").is_some() {
        return Some("Windows Terminal".to_string());
    }

    if let Ok(program) = std::env::var("TERM_PROGRAM")
        && !program.is_empty()
    {
        return Some(match std::env::var("TERM_PROGRAM_VERSION") {
            Ok(version) if !version.is_empty() => format!("{program} {version}"),
            _ => program,
        });
    }

    for key in ["TERMINAL", "TERM"] {
        if let Ok(value) = std::env::var(key) {
            let value = value.trim();
            if !value.is_empty()
                && value != "dumb"
                && value != "unknown"
                && value != "xdg-terminal-exec"
            {
                return Some(value.to_string());
            }
        }
    }

    None
}

/// Message locale from the environment.
fn locale() -> Option<String> {
    for key in ["LC_ALL", "LC_MESSAGES", "LANG"] {
        if let Ok(value) = std::env::var(key) {
            let value = value.trim();
            if !value.is_empty() {
                return Some(value.to_string());
            }
        }
    }
    None
}

/// System timezone.
fn timezone() -> Option<String> {
    if let Ok(tz) = std::env::var("TZ")
        && !tz.trim().is_empty()
    {
        return Some(tz.trim().to_string());
    }

    if let Ok(link) = std::fs::read_link("/etc/localtime") {
        let path = link.to_string_lossy();
        if let Some((_, zone)) = path.split_once("zoneinfo/") {
            return Some(zone.to_string());
        }
    }

    read_trimmed("/etc/timezone")
        .or_else(|| command("timedatectl", &["show", "-p", "Timezone", "--value"]))
        .or_else(|| {
            if cfg!(windows) {
                command("tzutil", &["/g"])
            } else {
                None
            }
        })
}

/// Motherboard vendor and model.
fn board() -> Option<String> {
    let vendor = read_trimmed("/sys/class/dmi/id/board_vendor");
    let name = read_trimmed("/sys/class/dmi/id/board_name");

    match (vendor, name) {
        (Some(vendor), Some(name)) => Some(format!("{vendor} {name}")),
        (None, Some(name)) => Some(name),
        (Some(vendor), None) => Some(vendor),
        (None, None) => None,
    }
}

/// BIOS/UEFI firmware version and date.
fn bios() -> Option<String> {
    let version = read_trimmed("/sys/class/dmi/id/bios_version")?
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .replace(" )", ")");
    match read_trimmed("/sys/class/dmi/id/bios_date") {
        Some(date) => Some(format!("{version} ({date})")),
        None => Some(version),
    }
}

/// Whether the machine booted in UEFI or legacy BIOS mode.
fn boot_mode() -> Option<String> {
    if std::path::Path::new("/sys/firmware/efi").exists() {
        return Some("UEFI".to_string());
    }

    if cfg!(windows) {
        if std::path::Path::new("C:\\Windows\\Boot\\EFI").exists() {
            return Some("UEFI".to_string());
        }
        return Some("BIOS".to_string());
    }

    if std::path::Path::new("/proc").exists() {
        return Some("BIOS (Legacy)".to_string());
    }

    None
}

/// Virtual machine or container detection.
fn virtualization() -> Option<String> {
    if std::path::Path::new("/.dockerenv").exists() {
        return Some("Docker".to_string());
    }

    if let Ok(container) = std::env::var("container")
        && !container.trim().is_empty()
    {
        return Some(container);
    }

    let vendor = read_trimmed("/sys/class/dmi/id/sys_vendor").unwrap_or_default();
    let product = read_trimmed("/sys/class/dmi/id/product_name").unwrap_or_default();
    let haystack = format!("{vendor} {product}").to_lowercase();

    let signatures: [(&str, &str); 10] = [
        ("qemu", "QEMU/KVM"),
        ("kvm", "KVM"),
        ("vmware", "VMware"),
        ("virtualbox", "VirtualBox"),
        ("innotek", "VirtualBox"),
        ("microsoft corporation", "Hyper-V"),
        ("xen", "Xen"),
        ("bochs", "Bochs"),
        ("parallels", "Parallels"),
        ("digital ocean", "DigitalOcean"),
    ];

    for (needle, name) in signatures {
        if haystack.contains(needle) {
            return Some(name.to_string());
        }
    }

    match command("systemd-detect-virt", &[]).as_deref() {
        Some("none") | None => {
            if cfg!(target_os = "linux") {
                Some("Bare metal".to_string())
            } else {
                None
            }
        }
        Some(other) => Some(other.to_string()),
    }
}

/// GPU kernel driver(s) and total VRAM.
fn gpu_driver() -> Option<String> {
    let entries = std::fs::read_dir("/sys/class/drm").ok()?;
    let mut drivers: Vec<String> = Vec::new();
    let mut vram: u64 = 0;

    for entry in entries.filter_map(Result::ok) {
        let name = entry.file_name().to_string_lossy().to_string();
        if !name.starts_with("card") || name.contains('-') {
            continue;
        }

        if let Some(uevent) = read_trimmed(&format!("/sys/class/drm/{name}/device/uevent")) {
            for line in uevent.lines() {
                if let Some(driver) = line.strip_prefix("DRIVER=")
                    && !drivers.iter().any(|known| known == driver)
                {
                    drivers.push(driver.to_string());
                }
            }
        }

        if let Some(total) =
            read_trimmed(&format!("/sys/class/drm/{name}/device/mem_info_vram_total"))
        {
            vram += total.parse::<u64>().unwrap_or(0);
        }
    }

    if drivers.is_empty() {
        return None;
    }

    let mut result = drivers.join(", ");
    if vram > 0 {
        result.push_str(&format!(" ({})", human_size(vram)));
    }
    Some(result)
}

/// Estimated battery time remaining.
fn battery_time() -> Option<String> {
    let entries = std::fs::read_dir("/sys/class/power_supply").ok()?;
    let mut remaining_wh = 0.0f64;
    let mut power_w = 0.0f64;

    for entry in entries.filter_map(Result::ok) {
        let name = entry.file_name().to_string_lossy().to_string();
        if !name.starts_with("BAT") {
            continue;
        }

        let path = entry.path();
        let read = |file: &str| -> Option<f64> {
            std::fs::read_to_string(path.join(file))
                .ok()?
                .trim()
                .parse()
                .ok()
        };

        if let (Some(energy), Some(power)) = (read("energy_now"), read("power_now")) {
            remaining_wh += energy / 1_000_000.0;
            power_w += power / 1_000_000.0;
        } else if let (Some(charge), Some(voltage), Some(current)) =
            (read("charge_now"), read("voltage_now"), read("current_now"))
        {
            remaining_wh += charge * voltage / 1e12;
            power_w += current * voltage / 1e12;
        }
    }

    if power_w <= 0.0 {
        return None;
    }

    let hours = remaining_wh / power_w;
    Some(format!(
        "{}h {:02}m remaining",
        hours.floor() as u64,
        ((hours % 1.0) * 60.0) as u64
    ))
}

/// Light or dark color scheme.
fn dark_mode() -> Option<String> {
    if let Some(scheme) = gsettings("org.gnome.desktop.interface", "color-scheme") {
        let scheme = scheme.to_lowercase();
        if scheme.contains("dark") {
            return Some("Dark".to_string());
        }
        if scheme.contains("light") {
            return Some("Light".to_string());
        }
    }

    if let Some(theme) = gsettings("org.gnome.desktop.interface", "gtk-theme") {
        return Some(
            if theme.to_lowercase().contains("dark") {
                "Dark"
            } else {
                "Light"
            }
            .to_string(),
        );
    }

    if cfg!(windows) {
        let output = command(
            "reg",
            &[
                "query",
                "HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize",
                "/v",
                "AppsUseLightTheme",
            ],
        )?;
        if output.contains("0x0") {
            return Some("Dark".to_string());
        }
        if output.contains("0x1") {
            return Some("Light".to_string());
        }
    }

    None
}

/// 1/5/15 minute load average.
fn load_average() -> Option<String> {
    let loadavg = read_trimmed("/proc/loadavg")?;
    let values: Vec<&str> = loadavg.split_whitespace().take(3).collect();
    if values.len() == 3 {
        Some(values.join(" "))
    } else {
        None
    }
}

/// Logged-in users.
fn users() -> Option<String> {
    let mut names: Vec<String> = Vec::new();
    if let Some(output) = command("who", &[]) {
        for line in output.lines() {
            if let Some(name) = line.split_whitespace().next()
                && !names.iter().any(|known| known == name)
            {
                names.push(name.to_string());
            }
        }
    }

    // Fall back to the current user when no session is recorded (common in
    // containers, SSH daemons and non-interactive shells).
    if names.is_empty()
        && let Ok(user) = std::env::var("USER").or_else(|_| std::env::var("USERNAME"))
        && !user.trim().is_empty()
    {
        names.push(user);
    }

    if names.is_empty() {
        return None;
    }

    Some(format!("{} ({})", names.len(), names.join(", ")))
}

/// PID 1 / init system.
fn init() -> Option<String> {
    if cfg!(windows) {
        return Some("Windows".to_string());
    }

    let name = command("ps", &["-p", "1", "-o", "comm="])?;
    let name = name.trim().to_string();

    if name == "systemd"
        && let Some(version) = command("systemctl", &["--version"])
        && let Some(first) = version.lines().next()
    {
        return Some(first.trim().to_string());
    }

    Some(name)
}

/// Wayland, X11 or the Windows desktop.
fn display_server() -> Option<String> {
    if std::env::var_os("WAYLAND_DISPLAY").is_some() {
        return Some("Wayland".to_string());
    }
    if std::env::var_os("DISPLAY").is_some() {
        return Some("X11".to_string());
    }
    if cfg!(windows) {
        return Some("Windows".to_string());
    }
    None
}

/// UI font.
fn font() -> Option<String> {
    gsettings("org.gnome.desktop.interface", "font-name")
        .or_else(|| xfconf("xsettings", "/Gtk/FontName"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn module_names_are_unique() {
        let mut names: Vec<&str> = EXTRA_MODULES.iter().map(|module| module.name).collect();
        names.sort();
        names.dedup();
        assert_eq!(names.len(), EXTRA_MODULES.len());
    }

    #[test]
    fn every_module_is_findable() {
        for module in EXTRA_MODULES {
            assert!(find(module.name).is_some(), "{} not found", module.name);
        }
        assert!(find("does-not-exist").is_none());
    }

    #[test]
    fn formats_human_sizes() {
        assert_eq!(human_size(512), "512 B");
        assert_eq!(human_size(1024), "1.0 KiB");
        assert_eq!(human_size(2 * 1024 * 1024 * 1024), "2.0 GiB");
    }

    #[test]
    fn collectors_do_not_panic() {
        for module in EXTRA_MODULES {
            let _ = (module.collect)();
        }
    }
}
