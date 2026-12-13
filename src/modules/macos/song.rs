use std::time::Duration;

use crate::modules::{cmd, enums::SongInfo};

pub fn get_song() -> Option<SongInfo> {
    // playerctl is the portable option (Spotify, Apple Music and VLC all
    // register with MPRIS when it is installed).
    let output = cmd::run(
        "playerctl",
        &[
            "metadata",
            "--format",
            "{{ artist }}\n{{ album }}\n{{ title }}",
        ],
        Duration::from_millis(800),
    )?;

    let mut lines = output.lines();
    Some(SongInfo {
        artist: lines.next().unwrap_or("Unknown Artist").trim().to_string(),
        album: lines.next().unwrap_or("Unknown Album").trim().to_string(),
        title: lines.next().unwrap_or("Unknown Song").trim().to_string(),
    })
}
