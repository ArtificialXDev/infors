use std::env;

pub fn get_de(_show_version: bool, _wm: Option<&str>) -> Option<String> {
    let raw = env::var("XDG_CURRENT_DESKTOP")
        .ok()
        .or_else(|| env::var("DESKTOP_SESSION").ok())?;

    // Entries look like `ubuntu:GNOME`; the most specific part is last.
    let name = raw.rsplit(':').next().unwrap_or(&raw).trim();
    if name.is_empty() {
        return None;
    }

    Some(normalize(name))
}

fn normalize(name: &str) -> String {
    match name.to_ascii_lowercase().as_str() {
        "gnome" => "GNOME".to_string(),
        "kde" | "plasma" | "kde-plasma" | "plasmawayland" => "KDE Plasma".to_string(),
        "xfce" | "xfce4" | "xfce4-session" => "Xfce".to_string(),
        "mate" => "MATE".to_string(),
        "lxqt" => "LXQt".to_string(),
        "cinnamon" => "Cinnamon".to_string(),
        "budgie" | "budgie-desktop" => "Budgie".to_string(),
        "unity" => "Unity".to_string(),
        "lumino" => "Lumina".to_string(),
        _ => name.to_string(),
    }
}
