use crate::modules::{enums::BatteryDisplayMode, parsers, sysctl};

/// ACPI state codes as documented by the FreeBSD `acpi_battery` driver.
fn state_name(state: u64) -> &'static str {
    match state {
        0 => "Not charging",
        1 => "Discharging",
        2 => "Charging",
        3 => "Critical",
        _ => "Unknown",
    }
}

pub fn get_battery(display_mode: BatteryDisplayMode) -> Vec<String> {
    let Some(life) = sysctl::u64("hw.acpi.battery.life") else {
        return Vec::new();
    };
    let percent = life.min(100) as u8;
    let state = state_name(sysctl::u64("hw.acpi.battery.state").unwrap_or(3));

    vec![format!(
        "(acpi0): {}",
        parsers::format_battery(percent, state, display_mode)
    )]
}
