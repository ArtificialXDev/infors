/// The Aqua session is the only desktop environment on macOS.
pub fn get_de(_show_version: bool, _wm: Option<&str>) -> Option<String> {
    Some("Aqua".to_string())
}
