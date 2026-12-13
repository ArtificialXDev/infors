use std::process::Command;
use std::time::Duration;

use crate::modules::cmd;

pub fn get_theme(_de: Option<&str>) -> Option<String> {
    let mut command = Command::new("defaults");
    command.args(["read", "-g", "AppleInterfaceStyle"]);

    let output = cmd::output(command, Duration::from_millis(800))?;
    let text = String::from_utf8_lossy(&output.stdout).trim().to_string();

    if output.status.success() {
        if text.is_empty() {
            Some("Dark".to_string())
        } else {
            Some(text)
        }
    } else if text.is_empty() {
        // `defaults` exits 1 with no output when the key is absent, which is
        // exactly the light appearance.
        Some("Light".to_string())
    } else {
        None
    }
}
