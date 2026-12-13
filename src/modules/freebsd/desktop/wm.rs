use std::time::Duration;

use crate::modules::cmd;

const WMS: &[&str] = &[
    "hyprland",
    "sway",
    "i3",
    "openbox",
    "fluxbox",
    "xfwm4",
    "kwin_x11",
    "kwin_wayland",
    "mutter",
    "dwm",
    "bspwm",
    "herbstluftwm",
    "awesome",
    "enlightenment",
    "icewm",
    "jwm",
    "wmaker",
];

fn normalize(name: &str) -> String {
    match name {
        "xfwm4" => "Xfwm4".to_string(),
        "kwin_x11" | "kwin_wayland" => "KWin".to_string(),
        "mutter" => "Mutter".to_string(),
        "hyperland" => "Hyprland".to_string(),
        other => other.to_string(),
    }
}

pub fn get_wm() -> Option<String> {
    let processes = cmd::run("ps", &["-axo", "comm="], Duration::from_millis(800))?;

    for line in processes.lines() {
        let name = line.trim().rsplit('/').next().unwrap_or("").trim();
        if let Some(wm) = WMS.iter().find(|wm| name.eq_ignore_ascii_case(wm)) {
            return Some(normalize(wm));
        }
    }

    None
}
