use std::path::Path;
use std::time::Duration;

use crate::modules::{cmd, enums::PackageShorthand, parsers};

/// pkg keeps one directory per installed package here on recent releases.
const PKG_DB: &str = "/var/db/pkg";

pub fn get_packages(shorthand: PackageShorthand) -> Option<String> {
    // `pkg info -q` prints one origin per installed package.
    let count = cmd::run("pkg", &["info", "-q"], Duration::from_millis(1500))
        .map(|text| parsers::count_pkg_info(&text))
        .filter(|count| *count > 0)
        .unwrap_or_else(|| parsers::count_subdirs(Path::new(PKG_DB)));

    if count == 0 {
        return None;
    }

    parsers::format_packages(&[(count, "pkg")], shorthand)
}
