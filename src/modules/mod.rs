#[cfg(target_os = "freebsd")]
pub mod freebsd;
#[cfg(target_os = "linux")]
pub mod linux;
#[cfg(target_os = "macos")]
pub mod macos;
#[cfg(target_os = "windows")]
pub mod windows;

// Re-export
#[cfg(target_os = "freebsd")]
pub use freebsd::*;
#[cfg(target_os = "linux")]
pub use linux::*;
#[cfg(target_os = "macos")]
pub use macos::*;
#[cfg(target_os = "windows")]
pub use windows::*;

pub mod ascii;
#[cfg_attr(not(any(target_os = "freebsd", target_os = "macos")), allow(dead_code))]
pub mod cmd;
pub mod colors;
pub mod distros;
pub mod donut;
pub mod enums;
pub mod extras;
pub mod helper;
// Some parsers are only consumed by the macOS or FreeBSD collectors, so each
// target sees part of this module as unused.
#[allow(dead_code)]
pub mod parsers;
#[cfg(any(target_os = "freebsd", target_os = "macos"))]
pub mod sysctl;
pub mod theme;
pub mod utils;
