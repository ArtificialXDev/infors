use std::time::Duration;

use crate::modules::{cmd, enums::DistroDisplay, parsers, parsers::OsVersion};

const SYSTEM_VERSION_PLIST: &str = "/System/Library/CoreServices/SystemVersion.plist";

pub fn get_distro(format: DistroDisplay) -> String {
    let info = read_plist().or_else(read_sw_vers).unwrap_or_default();
    parsers::format_macos_distro(&info, format)
}

/// Canonical logo key for `auto` ASCII art. Every Mac runs the same Apple art.
pub fn get_logo_id() -> &'static str {
    "macos"
}

/// The system plist is authoritative and needs no subprocess.
fn read_plist() -> Option<OsVersion> {
    let contents = std::fs::read_to_string(SYSTEM_VERSION_PLIST).ok()?;
    parsers::parse_system_version_plist(&contents)
}

/// Fallback for the rare image where the plist is unreadable.
fn read_sw_vers() -> Option<OsVersion> {
    let version = cmd::run("sw_vers", &["-productVersion"], Duration::from_millis(800))?;
    let build =
        cmd::run("sw_vers", &["-buildVersion"], Duration::from_millis(800)).unwrap_or_default();

    Some(OsVersion {
        name: "macOS".to_string(),
        version,
        build,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn distro_name_is_macos() {
        assert_eq!(get_distro(DistroDisplay::Name), "macOS");
    }

    #[test]
    fn distro_version_is_detectable() {
        let value = get_distro(DistroDisplay::NameVersion);
        assert!(value.starts_with("macOS "), "unexpected distro: {value}");
        assert!(value.len() > "macOS ".len());
    }
}
