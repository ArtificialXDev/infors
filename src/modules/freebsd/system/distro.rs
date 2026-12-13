use crate::modules::{enums::DistroDisplay, parsers, sysctl};

/// Canonical logo key for `auto` ASCII art; the FreeBSD art is shared by all
/// releases.
pub fn get_logo_id() -> &'static str {
    "freebsd"
}

pub fn get_distro(format: DistroDisplay) -> String {
    let version = sysctl::uname_release().unwrap_or_default();
    if version.is_empty() {
        return "FreeBSD".to_string();
    }
    parsers::format_freebsd_distro(&version, format)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn distro_name_is_freebsd() {
        assert_eq!(get_distro(DistroDisplay::Name), "FreeBSD");
    }

    #[test]
    fn distro_version_is_detectable() {
        let value = get_distro(DistroDisplay::NameVersion);
        assert!(value.starts_with("FreeBSD "), "unexpected distro: {value}");
    }
}
