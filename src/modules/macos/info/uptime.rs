use std::time::{SystemTime, UNIX_EPOCH};

use crate::modules::{enums::UptimeShorthand, parsers, sysctl};

pub fn get_uptime(shorthand: UptimeShorthand) -> Option<String> {
    let booted = sysctl::boot_time_seconds()?;
    let now = SystemTime::now().duration_since(UNIX_EPOCH).ok()?.as_secs();
    Some(parsers::format_uptime(
        now.saturating_sub(booted),
        shorthand,
    ))
}
