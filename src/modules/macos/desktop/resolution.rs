use std::ffi::c_void;

use crate::modules::parsers;

#[link(name = "CoreGraphics", kind = "framework")]
unsafe extern "C" {
    fn CGMainDisplayID() -> u32;
    fn CGDisplayPixelsWide(display: u32) -> usize;
    fn CGDisplayPixelsHigh(display: u32) -> usize;
    fn CGDisplayCopyDisplayMode(display: u32) -> *mut c_void;
    fn CGDisplayModeGetRefreshRate(mode: *mut c_void) -> f64;
    fn CGDisplayModeRelease(mode: *mut c_void);
}

pub fn get_resolution(refresh_rate: bool) -> Option<String> {
    // SAFETY: the CoreGraphics display calls are read-only, and the display
    // mode returned by `CGDisplayCopyDisplayMode` follows the create rule and
    // is released before this function returns.
    unsafe {
        let display = CGMainDisplayID();
        let width = CGDisplayPixelsWide(display) as u32;
        let height = CGDisplayPixelsHigh(display) as u32;
        if width == 0 || height == 0 {
            return None;
        }

        let rate = if refresh_rate {
            let mode = CGDisplayCopyDisplayMode(display);
            if mode.is_null() {
                None
            } else {
                let value = CGDisplayModeGetRefreshRate(mode);
                CGDisplayModeRelease(mode);
                (value > 1.0).then_some(value)
            }
        } else {
            None
        };

        Some(parsers::format_resolution(width, height, rate))
    }
}
