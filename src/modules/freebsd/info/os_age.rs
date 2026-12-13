use std::fs;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use crate::modules::{cmd, enums::OsAgeShorthand, parsers};

pub fn get_os_age(shorthand: OsAgeShorthand) -> Option<String> {
    let installed = install_epoch()?;
    let now = SystemTime::now().duration_since(UNIX_EPOCH).ok()?.as_secs();
    Some(parsers::format_age(
        now.saturating_sub(installed),
        shorthand,
    ))
}

/// UFS and ZFS usually expose a birth time; `stat -f %B` is the fallback and
/// prints 0 when it is unknown.
fn install_epoch() -> Option<u64> {
    if let Ok(metadata) = fs::metadata("/")
        && let Ok(created) = metadata.created()
        && let Ok(elapsed) = created.duration_since(UNIX_EPOCH)
        && elapsed.as_secs() > 0
    {
        return Some(elapsed.as_secs());
    }

    let output = cmd::run("stat", &["-f", "%B", "/"], Duration::from_millis(800))?;
    output
        .parse::<i64>()
        .ok()
        .filter(|value| *value > 0)
        .map(|value| value as u64)
}
