/// macOS has no replaceable window manager: WindowServer's compositor is part
/// of the operating system.
pub fn get_wm() -> Option<String> {
    Some("Quartz Compositor".to_string())
}
