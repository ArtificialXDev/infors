use std::time::Duration;

use crate::modules::{cmd, enums::BatteryDisplayMode, parsers};

pub fn get_battery(display_mode: BatteryDisplayMode) -> Vec<String> {
    let Some(text) = cmd::run("pmset", &["-g", "batt"], Duration::from_millis(1200)) else {
        return Vec::new();
    };

    parsers::parse_pmset_battery(&text)
        .iter()
        .map(|reading| {
            format!(
                "({}): {}",
                reading.name,
                parsers::format_battery(reading.percent, &reading.state, display_mode)
            )
        })
        .collect()
}
