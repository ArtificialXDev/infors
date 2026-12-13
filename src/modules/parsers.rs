//! Pure text parsers shared by the macOS and FreeBSD collectors.
//!
//! The collectors themselves only work on their own target, but everything in
//! this module is platform-independent and driven by committed fixtures in the
//! tests below, so the parsing logic stays covered on Linux CI too.

use std::path::Path;

use crate::modules::{
    enums::{
        BatteryDisplayMode, DiskDisplay, DiskSubtitle, DistroDisplay, MemoryUnit, OsAgeShorthand,
    },
    utils::{get_bar, human_size},
};

// ---------------------------------------------------------------------
// OS version and distro formatting
// ---------------------------------------------------------------------

/// The values read from `SystemVersion.plist` (or `sw_vers` as a fallback).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct OsVersion {
    pub name: String,
    pub version: String,
    pub build: String,
}

fn plist_value<'a>(xml: &'a str, key: &str) -> Option<&'a str> {
    let key_tag = format!("<key>{key}</key>");
    let key_start = xml.find(&key_tag)? + key_tag.len();
    let rest = &xml[key_start..];
    let value_start = rest.find("<string>")? + "<string>".len();
    let rest = &rest[value_start..];
    let value_end = rest.find("</string>")?;
    let value = rest[..value_end].trim();
    if value.is_empty() { None } else { Some(value) }
}

/// Parses the XML property list at `/System/Library/CoreServices/SystemVersion.plist`.
pub fn parse_system_version_plist(xml: &str) -> Option<OsVersion> {
    let version = plist_value(xml, "ProductVersion")?;
    let name = plist_value(xml, "ProductName").unwrap_or("macOS");
    let build = plist_value(xml, "ProductBuildVersion")
        .or_else(|| plist_value(xml, "BuildVersion"))
        .unwrap_or("");

    Some(OsVersion {
        name: name.to_string(),
        version: version.to_string(),
        build: build.to_string(),
    })
}

/// Apple's marketing codename for a macOS version such as `14.5`.
pub fn macos_codename(version: &str) -> Option<&'static str> {
    let mut parts = version.split('.');
    let major: u32 = parts.next()?.parse().ok()?;

    if major >= 26 {
        return match major {
            26 => Some("Tahoe"),
            _ => None,
        };
    }

    if major >= 11 {
        return match major {
            11 => Some("Big Sur"),
            12 => Some("Monterey"),
            13 => Some("Ventura"),
            14 => Some("Sonoma"),
            15 => Some("Sequoia"),
            _ => None,
        };
    }

    if major != 10 {
        return None;
    }

    let minor: u32 = parts.next().and_then(|m| m.parse().ok())?;
    match minor {
        16 => Some("Snow Leopard"),
        15 => Some("Catalina"),
        14 => Some("Mojave"),
        13 => Some("High Sierra"),
        12 => Some("Sierra"),
        11 => Some("El Capitan"),
        10 => Some("Yosemite"),
        9 => Some("Mavericks"),
        8 => Some("Mountain Lion"),
        7 => Some("Lion"),
        6 => Some("Snow Leopard"),
        5 => Some("Leopard"),
        4 => Some("Tiger"),
        3 => Some("Panther"),
        2 => Some("Jaguar"),
        1 => Some("Puma"),
        0 => Some("Cheetah"),
        _ => None,
    }
}

/// Renders a distro string in the shape selected by `DistroDisplay`.
pub fn format_distro(name: &str, model: &str, version: &str, display: DistroDisplay) -> String {
    let arch = std::env::consts::ARCH;
    let rendered = match display {
        DistroDisplay::Name => name.to_string(),
        DistroDisplay::NameVersion => format!("{name} {version}"),
        DistroDisplay::NameArch => format!("{name} {arch}"),
        DistroDisplay::NameModel => format!("{name} {model}"),
        DistroDisplay::NameModelVersion => format!("{name} {model} {version}"),
        DistroDisplay::NameModelArch => format!("{name} {model} {arch}"),
        DistroDisplay::NameModelVersionArch => format!("{name} {model} {version} {arch}"),
    };

    rendered.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// macOS: the codename fills the "model" slot of the distro display.
pub fn format_macos_distro(info: &OsVersion, display: DistroDisplay) -> String {
    let codename = macos_codename(&info.version).unwrap_or("");
    format_distro(&info.name, codename, &info.version, display)
}

/// FreeBSD has no codename, so the kernel version drives the version slot.
pub fn format_freebsd_distro(version: &str, display: DistroDisplay) -> String {
    format_distro("FreeBSD", "", version, display)
}

// ---------------------------------------------------------------------
// CPU
// ---------------------------------------------------------------------

const CPU_NOISE: [&str; 8] = [
    "(R)",
    "(r)",
    "(TM)",
    "(tm)",
    "CPU",
    "Processor",
    "Dual-Core",
    "Quad-Core",
];

/// Strips marketing noise from a CPU brand string.
///
/// A trailing `@ 2.60GHz` is removed because the clock is appended separately,
/// and vendor prefixes are dropped unless `show_brand` is set.
pub fn clean_cpu_brand(brand: &str, show_brand: bool) -> String {
    let mut text = brand.to_string();
    for noise in CPU_NOISE {
        text = text.replace(noise, "");
    }

    if let Some((head, _)) = text.split_once(" @ ") {
        text = head.to_string();
    }

    if !show_brand {
        for brand in ["AMD ", "Intel ", "Qualcomm ", "Apple "] {
            if let Some(stripped) = text.strip_prefix(brand) {
                text = stripped.to_string();
                break;
            }
        }
    }

    text.split_whitespace()
        .filter(|token| {
            token
                .strip_suffix("-Core")
                .is_none_or(|count| count.parse::<u32>().is_err())
        })
        .collect::<Vec<_>>()
        .join(" ")
}

/// Formats a CPU clock given in MHz, using GHz above 1000MHz.
pub fn format_clock(mhz: u64, shorthand: bool) -> String {
    if mhz < 1000 {
        return format!("{mhz}MHz");
    }

    let mut ghz = mhz as f64 / 1000.0;
    if shorthand {
        ghz = (ghz * 10.0).round() / 10.0;
    }
    format!("{ghz:.1}GHz")
}

/// Assembles `brand (cores) @ clock` for the macOS and FreeBSD collectors.
pub fn format_cpu(
    brand: &str,
    cores: Option<u32>,
    freq_mhz: Option<u64>,
    shorthand: bool,
) -> String {
    let mut output = brand.to_string();
    if let Some(cores) = cores {
        output.push_str(&format!(" ({cores})"));
    }
    if let Some(mhz) = freq_mhz {
        output.push_str(&format!(" @ {}", format_clock(mhz, shorthand)));
    }
    output
}

// ---------------------------------------------------------------------
// Memory
// ---------------------------------------------------------------------

/// Formats used/total bytes with an optional percentage, honouring `MemoryUnit`.
pub fn format_memory(used_bytes: u64, total_bytes: u64, percent: bool, unit: MemoryUnit) -> String {
    let (divisor, unit_str) = match unit {
        MemoryUnit::KiB => (1024.0, "KiB"),
        MemoryUnit::MiB => (1024.0 * 1024.0, "MiB"),
        MemoryUnit::GiB => (1024.0 * 1024.0 * 1024.0, "GiB"),
    };

    let used = used_bytes as f64 / divisor;
    let total = total_bytes as f64 / divisor;

    let percent_str = if percent && total > 0.0 {
        format!(" ({:.0}%)", used / total * 100.0)
    } else {
        String::new()
    };

    format!("{used:.1}{unit_str} / {total:.1}{unit_str}{percent_str}")
}

// ---------------------------------------------------------------------
// Uptime and OS age
// ---------------------------------------------------------------------

/// Same wording as the Linux uptime module so layouts look identical.
pub fn format_uptime(seconds: u64, shorthand: crate::modules::enums::UptimeShorthand) -> String {
    use crate::modules::enums::UptimeShorthand;
    use std::fmt::Write;

    let days = seconds / 86_400;
    let hours = (seconds / 3_600) % 24;
    let minutes = (seconds / 60) % 60;

    let mut buffer = String::with_capacity(32);

    match shorthand {
        UptimeShorthand::Full => {
            if days > 0 {
                let _ = write!(buffer, "{days} day{}, ", if days != 1 { "s" } else { "" });
            }
            if hours > 0 {
                let _ = write!(
                    buffer,
                    "{hours} hour{}, ",
                    if hours != 1 { "s" } else { "" }
                );
            }
            if minutes > 0 {
                let _ = write!(
                    buffer,
                    "{minutes} minute{}",
                    if minutes != 1 { "s" } else { "" }
                );
            }
            if buffer.is_empty() {
                let _ = write!(buffer, "{seconds} seconds");
            }
        }
        UptimeShorthand::Tiny => {
            if days > 0 {
                let _ = write!(buffer, "{days}d");
            }
            if hours > 0 {
                if !buffer.is_empty() {
                    buffer.push(' ');
                }
                let _ = write!(buffer, "{hours}h");
            }
            if minutes > 0 {
                if !buffer.is_empty() {
                    buffer.push(' ');
                }
                let _ = write!(buffer, "{minutes}m");
            }
            if buffer.is_empty() {
                let _ = write!(buffer, "{seconds}s");
            }
        }
        UptimeShorthand::Seconds => {
            let _ = write!(buffer, "{seconds}s");
        }
    }

    buffer.trim_end_matches([' ', ',']).to_string()
}

/// Formats the time since a filesystem creation timestamp.
pub fn format_age(seconds: u64, shorthand: OsAgeShorthand) -> String {
    let days = seconds / 86_400;
    let hours = (seconds / 3_600) % 24;
    let minutes = (seconds / 60) % 60;

    match shorthand {
        OsAgeShorthand::Full => {
            let mut parts = Vec::new();
            if days > 0 {
                parts.push(format!("{days} day{}", if days != 1 { "s" } else { "" }));
            }
            if hours > 0 {
                parts.push(format!("{hours} hour{}", if hours != 1 { "s" } else { "" }));
            }
            if minutes > 0 {
                parts.push(format!(
                    "{minutes} minute{}",
                    if minutes != 1 { "s" } else { "" }
                ));
            }
            if parts.is_empty() {
                format!("{seconds} seconds")
            } else {
                parts.join(", ")
            }
        }
        OsAgeShorthand::Tiny => {
            if days > 0 {
                format!("{days} days")
            } else if hours > 0 {
                format!("{hours} hours")
            } else {
                format!("{minutes} minutes")
            }
        }
        OsAgeShorthand::Seconds => format!("{seconds}s"),
    }
}

// ---------------------------------------------------------------------
// Battery
// ---------------------------------------------------------------------

/// One battery as reported by `pmset -g batt` or the FreeBSD ACPI sysctls.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BatteryReading {
    pub name: String,
    pub percent: u8,
    pub state: String,
}

/// Normalises vendor state strings (`charging`, `AC attached`, ...).
pub fn normalize_battery_state(raw: &str) -> String {
    let lowered = raw.trim().to_ascii_lowercase();
    match lowered.as_str() {
        "" => "Unknown".to_string(),
        "charging" => "Charging".to_string(),
        "discharging" => "Discharging".to_string(),
        "charged" => "Charged".to_string(),
        "finishing charge" => "Finishing Charge".to_string(),
        "not charging" => "Not charging".to_string(),
        "ac attached" => "AC attached".to_string(),
        "critical" => "Critical".to_string(),
        other => {
            let mut chars = other.chars();
            match chars.next() {
                Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
                None => "Unknown".to_string(),
            }
        }
    }
}

/// Parses the `-InternalBattery-0 (id=…) 85%; discharging; …` lines of `pmset`.
pub fn parse_pmset_battery(text: &str) -> Vec<BatteryReading> {
    let mut readings = Vec::new();

    for line in text.lines() {
        let Some(percent_at) = line.find('%') else {
            continue;
        };

        let before = &line[..percent_at];
        let Some(percent) = before
            .split_whitespace()
            .next_back()
            .and_then(|token| token.parse::<u8>().ok())
        else {
            continue;
        };

        let name = before
            .split('(')
            .next()
            .unwrap_or("")
            .trim()
            .trim_start_matches('-')
            .trim();
        let name = if name.is_empty() {
            "Battery".to_string()
        } else {
            name.to_string()
        };

        let after = &line[percent_at + 1..];
        let state = after
            .split(';')
            .find(|part| !part.trim().is_empty())
            .unwrap_or("")
            .trim();

        readings.push(BatteryReading {
            name,
            percent: percent.min(100),
            state: normalize_battery_state(state),
        });
    }

    readings
}

/// Renders one battery line in the same shape as the Linux collector.
pub fn format_battery(percent: u8, state: &str, mode: BatteryDisplayMode) -> String {
    match mode {
        BatteryDisplayMode::Bar => get_bar(percent),
        BatteryDisplayMode::InfoBar => format!("{percent}% [{state}] {}", get_bar(percent)),
        BatteryDisplayMode::BarInfo => format!("{} {percent}% [{state}]", get_bar(percent)),
        BatteryDisplayMode::Off => format!("{percent}% [{state}]"),
    }
}

// ---------------------------------------------------------------------
// Shell
// ---------------------------------------------------------------------

/// Strips the stray words shells add to `--version` output.
pub fn clean_shell_string(raw: &str) -> String {
    raw.replace(", version", "")
        .replace("xonsh/", "xonsh ")
        .replace("options", "")
        .split('(')
        .next()
        .unwrap_or("")
        .trim()
        .to_string()
}

// ---------------------------------------------------------------------
// GPU
// ---------------------------------------------------------------------

/// Classifies a GPU by its marketing name, mirroring the Linux labels.
pub fn classify_gpu_name(name: &str) -> Option<&'static str> {
    let lowered = name.to_ascii_lowercase();
    if lowered.contains("apple") || lowered.contains("intel") {
        Some("Integrated")
    } else if lowered.contains("nvidia")
        || lowered.contains("geforce")
        || lowered.contains("radeon")
        || lowered.contains("amd")
    {
        Some("Discrete")
    } else if lowered.contains("virtio") || lowered.contains("qxl") || lowered.contains("vmware") {
        Some("Virtual")
    } else {
        None
    }
}

/// Extracts `Chipset Model:` names from `system_profiler SPDisplaysDataType`.
pub fn parse_system_profiler_displays(text: &str) -> Vec<String> {
    let mut gpus: Vec<String> = Vec::new();

    for line in text.lines() {
        let trimmed = line.trim();
        let Some((key, value)) = trimmed.split_once(':') else {
            continue;
        };
        if key.trim() != "Chipset Model" {
            continue;
        }

        let name = value.trim();
        if name.is_empty() || gpus.iter().any(|known| known == name) {
            continue;
        }

        let mut label = name.to_string();
        if let Some(role) = classify_gpu_name(name)
            && !label.contains(&format!("[{role}]"))
        {
            label.push_str(&format!(" [{role}]"));
        }
        gpus.push(label);
    }

    gpus
}

/// Extracts display-class devices from `pciconf -lv` on FreeBSD.
pub fn parse_pciconf_gpus(text: &str) -> Vec<String> {
    struct Device {
        display: bool,
        vendor: Option<String>,
        device: Option<String>,
    }

    let mut gpus = Vec::new();
    let mut current: Option<Device> = None;

    let flush = |device: Option<Device>, gpus: &mut Vec<String>| {
        let Some(device) = device else { return };
        if !device.display {
            return;
        }
        let label = match (device.vendor, device.device) {
            (Some(vendor), Some(model)) => format!("{vendor} {model}"),
            (Some(vendor), None) => vendor,
            (None, Some(model)) => model,
            (None, None) => "GPU".to_string(),
        };
        let mut label = label.split_whitespace().collect::<Vec<_>>().join(" ");
        if let Some(role) = classify_gpu_name(&label)
            && !label.contains(&format!("[{role}]"))
        {
            label.push_str(&format!(" [{role}]"));
        }
        gpus.push(label);
    };

    for line in text.lines() {
        let trimmed = line.trim();

        if !line.starts_with([' ', '\t']) && trimmed.contains("@pci") {
            flush(current.take(), &mut gpus);
            let display = trimmed.contains("class=0x0300")
                || trimmed.contains("class=0x0302")
                || trimmed.contains("class=0x0380")
                || trimmed.starts_with("vgapci")
                || trimmed.starts_with("disp0");
            current = Some(Device {
                display,
                vendor: None,
                device: None,
            });
            continue;
        }

        let Some(device) = current.as_mut() else {
            continue;
        };
        let Some((key, value)) = trimmed.split_once('=') else {
            continue;
        };
        let value = value.trim().trim_matches('\'').to_string();
        match key.trim() {
            "vendor" => device.vendor = Some(value),
            "device" => device.device = Some(value),
            _ => {}
        }
    }

    flush(current, &mut gpus);

    let mut deduped: Vec<String> = Vec::new();
    for gpu in gpus {
        if !deduped.iter().any(|known| known == &gpu) {
            deduped.push(gpu);
        }
    }
    deduped
}

// ---------------------------------------------------------------------
// Disk and resolution
// ---------------------------------------------------------------------

/// Builds the disk label from the same `DiskSubtitle` modes Linux honours.
pub fn disk_label(device: &str, mount: &str, mode: DiskSubtitle) -> String {
    let subtitle = match mode {
        DiskSubtitle::Name => device.to_string(),
        DiskSubtitle::Dir => mount
            .rsplit('/')
            .find(|part| !part.is_empty())
            .unwrap_or("")
            .to_string(),
        DiskSubtitle::None => String::new(),
        DiskSubtitle::Mount => mount.to_string(),
    };

    if subtitle.is_empty() {
        "Disk".to_string()
    } else {
        format!("Disk ({subtitle})")
    }
}

/// Builds the disk value from byte counts, using the same display modes.
pub fn disk_value(used_bytes: u64, total_bytes: u64, mode: DiskDisplay) -> String {
    let usage = format!("{} / {}", human_size(used_bytes), human_size(total_bytes));
    let percent = if total_bytes == 0 {
        0
    } else {
        ((used_bytes as f64 / total_bytes as f64) * 100.0).round() as u8
    };

    match mode {
        DiskDisplay::Info => usage,
        DiskDisplay::Percentage => format!("{percent}% {}", get_bar(percent)),
        DiskDisplay::InfoBar => format!("{usage} {}", get_bar(percent)),
        DiskDisplay::BarInfo => format!("{} {usage}", get_bar(percent)),
        DiskDisplay::Bar => get_bar(percent),
    }
}

/// Formats a resolution, optionally with a refresh rate.
pub fn format_resolution(width: u32, height: u32, refresh: Option<f64>) -> String {
    match refresh {
        Some(rate) if rate > 1.0 => format!("{width}x{height} @ {rate:.0}Hz"),
        _ => format!("{width}x{height}"),
    }
}

/// Reads the active mode out of `xrandr --current` output.
pub fn parse_xrandr_resolution(text: &str) -> Option<String> {
    let line = text.lines().find(|line| line.contains("current "))?;
    let after = line.split_once("current ")?.1;
    let dimensions = after.split(',').next()?.trim();

    let (width, height) = dimensions.split_once('x')?;
    let width: u32 = width.trim().parse().ok()?;
    let height: u32 = height.trim().parse().ok()?;

    let refresh = text
        .lines()
        .filter_map(|line| line.split_whitespace().find(|token| token.contains('*')))
        .find_map(|token| token.trim_end_matches(['*', '+']).parse::<f64>().ok())
        .filter(|rate| *rate > 1.0);

    Some(format_resolution(width, height, refresh))
}

// ---------------------------------------------------------------------
// Packages
// ---------------------------------------------------------------------

/// Counts installed packages from `pkg info -q` (one origin per line).
pub fn count_pkg_info(text: &str) -> u64 {
    text.lines().filter(|line| !line.trim().is_empty()).count() as u64
}

/// Counts immediate subdirectories of `path`, the shape Homebrew Cellars and
/// MacPorts' `software/` directory use.
pub fn count_subdirs(path: &Path) -> u64 {
    let Ok(entries) = std::fs::read_dir(path) else {
        return 0;
    };
    entries
        .filter_map(Result::ok)
        .filter(|entry| entry.file_type().map(|kind| kind.is_dir()).unwrap_or(false))
        .count() as u64
}

/// Renders package counts in the same shape as the Linux collector.
pub fn format_packages(
    entries: &[(u64, &str)],
    shorthand: crate::modules::enums::PackageShorthand,
) -> Option<String> {
    use crate::modules::enums::PackageShorthand;

    let total: u64 = entries.iter().map(|(count, _)| count).sum();
    if total == 0 || entries.is_empty() {
        return None;
    }

    match shorthand {
        PackageShorthand::Off => Some(format!("{total} total")),
        PackageShorthand::On => Some(
            entries
                .iter()
                .map(|(count, manager)| format!("{count} ({manager})"))
                .collect::<Vec<_>>()
                .join(", "),
        ),
        PackageShorthand::Tiny => Some(format!(
            "{total} ({})",
            entries
                .iter()
                .map(|(_, manager)| *manager)
                .collect::<Vec<_>>()
                .join(", ")
        )),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::modules::enums::{
        BatteryDisplayMode, DiskDisplay, DiskSubtitle, DistroDisplay, MemoryUnit, OsAgeShorthand,
        PackageShorthand, UptimeShorthand,
    };

    const SYSTEM_VERSION_PLIST: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
	<key>BuildID</key>
	<string>23F79</string>
	<key>ProductBuildVersion</key>
	<string>23F79</string>
	<key>ProductCopyright</key>
	<string>1983-2024 Apple Inc.</string>
	<key>ProductName</key>
	<string>macOS</string>
	<key>ProductUserVisibleVersion</key>
	<string>14.5</string>
	<key>ProductVersion</key>
	<string>14.5</string>
	<key>iOSSupportVersion</key>
	<string>17.5</string>
</dict>
</plist>
"#;

    const PMSET_CHARGING: &str = "Now drawing from 'AC Power'
 -InternalBattery-0 (id=4653155)\t85%; charging; 0:42 remaining present: true
";

    const PMSET_DISCHARGING: &str = "Now drawing from 'Battery Power'
 -InternalBattery-0 (id=4653155)\t23%; discharging; 3:12 remaining present: true
";

    const SYSTEM_PROFILER: &str = "Graphics/Displays:

    Apple M1 Pro:

      Chipset Model: Apple M1 Pro
      Type: GPU
      Bus: Built-In
      Total Number of Cores: 16
      Vendor: Apple (0x106b)
      Metal Support: Metal 3

    AMD Radeon Pro 5500M:

      Chipset Model: AMD Radeon Pro 5500M
      Type: GPU
      Bus: PCIe
";

    const PCICONF: &str =
        "hostb0@pci0:0:0:0:\tclass=0x060000 rev=0x00 hdr=0x00 vendor=0x8086 device=0x9a14
    vendor     = 'Intel Corporation'
    device     = '11th Gen Core Processor Host Bridge/DRAM Registers'
    class      = bridge
vgapci0@pci0:0:2:0:\tclass=0x030000 rev=0x0c hdr=0x00 vendor=0x8086 device=0x9a60
    vendor     = 'Intel Corporation'
    device     = 'Alder Lake-P GT2 [Iris Xe Graphics]'
    class      = display
    subclass   = VGA
amdgpu0@pci0:1:0:0:\tclass=0x030000 rev=0xc0 hdr=0x00 vendor=0x1002 device=0x73df
    vendor     = 'Advanced Micro Devices, Inc. [AMD/ATI]'
    device     = 'Navi 22 [Radeon RX 6700/6700 XT]'
    class      = display
";

    const XRANDR: &str = r#"Screen 0: minimum 8 x 8, current 2560 x 1440, maximum 32767 x 32767
DP-1 connected primary 2560x1440+0+0 (normal left inverted right x axis y axis) 597mm x 336mm
   2560x1440     59.95 +  143.91*  120.00
   1920x1080     60.00    59.94
"#;

    #[test]
    fn parses_system_version_plist() {
        let info = parse_system_version_plist(SYSTEM_VERSION_PLIST).expect("plist should parse");
        assert_eq!(info.name, "macOS");
        assert_eq!(info.version, "14.5");
        assert_eq!(info.build, "23F79");
    }

    #[test]
    fn plist_without_product_version_is_none() {
        assert!(parse_system_version_plist("<plist></plist>").is_none());
    }

    #[test]
    fn maps_macos_codenames() {
        assert_eq!(macos_codename("14.5"), Some("Sonoma"));
        assert_eq!(macos_codename("15.0"), Some("Sequoia"));
        assert_eq!(macos_codename("11.2.3"), Some("Big Sur"));
        assert_eq!(macos_codename("10.15.7"), Some("Catalina"));
        assert_eq!(macos_codename("26.0"), Some("Tahoe"));
        assert_eq!(macos_codename("99.1"), None);
    }

    #[test]
    fn formats_macos_distro_variants() {
        let info = OsVersion {
            name: "macOS".into(),
            version: "14.5".into(),
            build: "23F79".into(),
        };
        assert_eq!(format_macos_distro(&info, DistroDisplay::Name), "macOS");
        assert_eq!(
            format_macos_distro(&info, DistroDisplay::NameVersion),
            "macOS 14.5"
        );
        assert_eq!(
            format_macos_distro(&info, DistroDisplay::NameModelVersion),
            "macOS Sonoma 14.5"
        );
        assert_eq!(
            format_macos_distro(&info, DistroDisplay::NameModel),
            "macOS Sonoma"
        );
    }

    #[test]
    fn formats_freebsd_distro_variants() {
        assert_eq!(
            format_freebsd_distro("14.1-RELEASE", DistroDisplay::Name),
            "FreeBSD"
        );
        assert_eq!(
            format_freebsd_distro("14.1-RELEASE", DistroDisplay::NameVersion),
            "FreeBSD 14.1-RELEASE"
        );
        assert_eq!(
            format_freebsd_distro("14.1-RELEASE", DistroDisplay::NameModel),
            "FreeBSD"
        );
    }

    #[test]
    fn cleans_cpu_brand_strings() {
        assert_eq!(clean_cpu_brand("Apple M1 Pro", true), "Apple M1 Pro");
        assert_eq!(clean_cpu_brand("Apple M1 Pro", false), "M1 Pro");
        assert_eq!(
            clean_cpu_brand("Intel(R) Core(TM) i7-9750H CPU @ 2.60GHz", false),
            "Core i7-9750H"
        );
        assert_eq!(
            clean_cpu_brand("AMD Ryzen 7 5800X 8-Core Processor", false),
            "Ryzen 7 5800X"
        );
    }

    #[test]
    fn formats_clocks_and_cpu_lines() {
        assert_eq!(format_clock(800, true), "800MHz");
        assert_eq!(format_clock(2600, false), "2.6GHz");
        assert_eq!(
            format_cpu("Apple M1 Pro", Some(10), None, true),
            "Apple M1 Pro (10)"
        );
        assert_eq!(
            format_cpu("Intel Core i7-9750H", Some(12), Some(2600), true),
            "Intel Core i7-9750H (12) @ 2.6GHz"
        );
    }

    #[test]
    fn formats_memory_in_every_unit() {
        let total = 16u64 * 1024 * 1024 * 1024;
        let used = 8u64 * 1024 * 1024 * 1024;
        assert_eq!(
            format_memory(used, total, false, MemoryUnit::GiB),
            "8.0GiB / 16.0GiB"
        );
        assert_eq!(
            format_memory(used, total, true, MemoryUnit::GiB),
            "8.0GiB / 16.0GiB (50%)"
        );
        assert_eq!(
            format_memory(used, total, false, MemoryUnit::MiB),
            "8192.0MiB / 16384.0MiB"
        );
    }

    #[test]
    fn memory_without_total_never_divides_by_zero() {
        let value = format_memory(0, 0, true, MemoryUnit::GiB);
        assert_eq!(value, "0.0GiB / 0.0GiB");
    }

    #[test]
    fn formats_uptime_like_linux() {
        assert_eq!(
            format_uptime(86_400 + 3_600 + 120, UptimeShorthand::Full),
            "1 day, 1 hour, 2 minutes"
        );
        assert_eq!(format_uptime(90, UptimeShorthand::Tiny), "1m");
        assert_eq!(format_uptime(15, UptimeShorthand::Seconds), "15s");
    }

    #[test]
    fn formats_os_age() {
        assert_eq!(format_age(86_400 * 5 + 300, OsAgeShorthand::Tiny), "5 days");
        assert_eq!(format_age(42, OsAgeShorthand::Seconds), "42s");
        assert!(format_age(86_400 + 3_600, OsAgeShorthand::Full).contains("1 day"));
    }

    #[test]
    fn parses_pmset_charging_battery() {
        let readings = parse_pmset_battery(PMSET_CHARGING);
        assert_eq!(readings.len(), 1);
        assert_eq!(readings[0].name, "InternalBattery-0");
        assert_eq!(readings[0].percent, 85);
        assert_eq!(readings[0].state, "Charging");
    }

    #[test]
    fn parses_pmset_discharging_battery() {
        let readings = parse_pmset_battery(PMSET_DISCHARGING);
        assert_eq!(readings[0].percent, 23);
        assert_eq!(readings[0].state, "Discharging");
    }

    #[test]
    fn pmset_without_battery_is_empty() {
        assert!(parse_pmset_battery("Now drawing from 'AC Power'\n").is_empty());
    }

    #[test]
    fn normalizes_battery_states() {
        assert_eq!(
            normalize_battery_state("finishing charge"),
            "Finishing Charge"
        );
        assert_eq!(normalize_battery_state("charged"), "Charged");
        assert_eq!(normalize_battery_state("AC attached"), "AC attached");
        assert_eq!(normalize_battery_state(""), "Unknown");
    }

    #[test]
    fn formats_battery_display_modes() {
        assert_eq!(
            format_battery(85, "Charging", BatteryDisplayMode::Off),
            "85% [Charging]"
        );
        assert!(
            format_battery(85, "Charging", BatteryDisplayMode::Bar).starts_with('['),
            "bar mode should render blocks"
        );
        assert!(
            format_battery(85, "Charging", BatteryDisplayMode::InfoBar)
                .starts_with("85% [Charging]")
        );
    }

    #[test]
    fn cleans_shell_version_strings() {
        assert_eq!(
            clean_shell_string("bash, version 5.2.15(1)-release (aarch64-apple-darwin)"),
            "bash 5.2.15"
        );
        assert_eq!(
            clean_shell_string("/opt/homebrew/bin/fish "),
            "/opt/homebrew/bin/fish"
        );
    }

    #[test]
    fn parses_system_profiler_displays() {
        let gpus = parse_system_profiler_displays(SYSTEM_PROFILER);
        assert_eq!(
            gpus,
            vec![
                "Apple M1 Pro [Integrated]".to_string(),
                "AMD Radeon Pro 5500M [Discrete]".to_string()
            ]
        );
    }

    #[test]
    fn system_profiler_without_chipsets_is_empty() {
        assert!(parse_system_profiler_displays("Graphics/Displays:\n\n    Displays:\n").is_empty());
    }

    #[test]
    fn parses_pciconf_display_devices_only() {
        let gpus = parse_pciconf_gpus(PCICONF);
        assert_eq!(
            gpus,
            vec![
                "Intel Corporation Alder Lake-P GT2 [Iris Xe Graphics] [Integrated]".to_string(),
                "Advanced Micro Devices, Inc. [AMD/ATI] Navi 22 [Radeon RX 6700/6700 XT] [Discrete]"
                    .to_string()
            ]
        );
    }

    #[test]
    fn pciconf_without_gpus_is_empty() {
        assert!(parse_pciconf_gpus("").is_empty());
    }

    #[test]
    fn builds_disk_labels() {
        assert_eq!(disk_label("/dev/disk3s1", "/", DiskSubtitle::Dir), "Disk");
        assert_eq!(
            disk_label("/dev/disk3s5", "/System/Volumes/Data", DiskSubtitle::Dir),
            "Disk (Data)"
        );
        assert_eq!(
            disk_label("/dev/ada0p2", "/", DiskSubtitle::Mount),
            "Disk (/)"
        );
        assert_eq!(
            disk_label("/dev/ada0p2", "/", DiskSubtitle::Name),
            "Disk (/dev/ada0p2)"
        );
    }

    #[test]
    fn builds_disk_values() {
        let total = 500u64 * 1024 * 1024 * 1024;
        let used = 250u64 * 1024 * 1024 * 1024;
        assert_eq!(disk_value(used, total, DiskDisplay::Info), "250G / 500G");
        assert!(disk_value(used, total, DiskDisplay::Percentage).starts_with("50%"));
        assert!(disk_value(0, 0, DiskDisplay::Percentage).starts_with("0%"));
    }

    #[test]
    fn formats_and_parses_resolution() {
        assert_eq!(format_resolution(2560, 1440, None), "2560x1440");
        assert_eq!(
            format_resolution(2560, 1440, Some(143.912)),
            "2560x1440 @ 144Hz"
        );
        assert_eq!(
            parse_xrandr_resolution(XRANDR).as_deref(),
            Some("2560x1440 @ 144Hz")
        );
        assert!(parse_xrandr_resolution("no screen here").is_none());
    }

    #[test]
    fn counts_pkg_info_lines() {
        assert_eq!(count_pkg_info("pkgconf-2.1.1\ngit-2.45.2\n\n"), 2);
        assert_eq!(count_pkg_info(""), 0);
    }

    #[test]
    fn counts_subdirectories() {
        let unique = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let root = std::env::temp_dir().join(format!("infors_parsers_subdirs_{unique}"));
        std::fs::create_dir_all(root.join("one/1.0")).unwrap();
        std::fs::create_dir_all(root.join("two/2.0")).unwrap();
        std::fs::write(root.join("file.txt"), b"x").unwrap();

        assert_eq!(count_subdirs(&root), 2);
        assert_eq!(count_subdirs(&root.join("missing")), 0);

        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn formats_package_counts() {
        let entries = [(12u64, "homebrew"), (3u64, "macports")];
        assert_eq!(
            format_packages(&entries, PackageShorthand::Off).as_deref(),
            Some("15 total")
        );
        assert_eq!(
            format_packages(&entries, PackageShorthand::On).as_deref(),
            Some("12 (homebrew), 3 (macports)")
        );
        assert_eq!(
            format_packages(&entries, PackageShorthand::Tiny).as_deref(),
            Some("15 (homebrew, macports)")
        );
        assert!(format_packages(&[], PackageShorthand::On).is_none());
    }
}
