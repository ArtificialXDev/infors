use std::time::Duration;

use crate::modules::{cmd, parsers};

pub fn get_resolution(refresh_rate: bool) -> Option<String> {
    let output = cmd::run("xrandr", &["--current"], Duration::from_millis(1000))?;
    let resolution = parsers::parse_xrandr_resolution(&output)?;

    if refresh_rate {
        Some(resolution)
    } else {
        Some(
            resolution
                .split(" @ ")
                .next()
                .unwrap_or(&resolution)
                .to_string(),
        )
    }
}
