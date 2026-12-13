use std::time::Duration;

use crate::modules::cmd;

pub fn get_theme(_de: Option<&str>) -> Option<String> {
    let value = cmd::run(
        "gsettings",
        &["get", "org.gnome.desktop.interface", "gtk-theme"],
        Duration::from_millis(800),
    )?;

    let name = value.trim().trim_matches('\'');
    if name.is_empty() {
        None
    } else {
        Some(format!("{name} [GTK3]"))
    }
}
