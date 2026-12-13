use std::path::Path;

use crate::modules::{enums::PackageShorthand, parsers};

/// Both Apple Silicon and Intel Homebrew prefixes.
const HOMEBREW_CELLARS: [&str; 2] = ["/opt/homebrew/Cellar", "/usr/local/Cellar"];
/// MacPorts installs one directory per port under this path.
const MACPORTS_SOFTWARE: &str = "/opt/local/var/macports/software";

pub fn get_packages(shorthand: PackageShorthand) -> Option<String> {
    let mut entries: Vec<(u64, &str)> = Vec::new();

    let brew: u64 = HOMEBREW_CELLARS
        .iter()
        .map(|path| parsers::count_subdirs(Path::new(path)))
        .sum();
    if brew > 0 {
        entries.push((brew, "homebrew"));
    }

    let ports = parsers::count_subdirs(Path::new(MACPORTS_SOFTWARE));
    if ports > 0 {
        entries.push((ports, "macports"));
    }

    parsers::format_packages(&entries, shorthand)
}
