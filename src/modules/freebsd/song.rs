use std::time::Duration;

use crate::modules::{cmd, enums::SongInfo};

pub fn get_song() -> Option<SongInfo> {
    if let Some(output) = cmd::run(
        "playerctl",
        &[
            "metadata",
            "--format",
            "{{ artist }}\n{{ album }}\n{{ title }}",
        ],
        Duration::from_millis(800),
    ) {
        return Some(parse_track(&output));
    }

    // mpd is common on FreeBSD desktops.
    if let Some(output) = cmd::run(
        "mpc",
        &["-f", "%artist% \n%album% \n%title%", "current"],
        Duration::from_millis(800),
    ) {
        return Some(parse_track(&output));
    }

    None
}

fn parse_track(output: &str) -> SongInfo {
    let mut lines = output.lines();
    SongInfo {
        artist: lines.next().unwrap_or("Unknown Artist").trim().to_string(),
        album: lines.next().unwrap_or("Unknown Album").trim().to_string(),
        title: lines.next().unwrap_or("Unknown Song").trim().to_string(),
    }
}
