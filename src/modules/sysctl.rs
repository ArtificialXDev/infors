//! `sysctl` and `uname` access shared by the macOS and FreeBSD collectors.
//!
//! Every lookup is best-effort: an unknown key, a permission error or a
//! short read yields `None` so a missing knob never turns into a panic.

use std::ffi::{CStr, CString};
use std::ptr::null_mut;

/// Reads the raw value of a sysctl by name.
pub fn raw(name: &str) -> Option<Vec<u8>> {
    let c_name = CString::new(name).ok()?;

    let mut size: libc::size_t = 0;
    // SAFETY: the name is a valid NUL-terminated C string and a null output
    // pointer asks libc for the required buffer size only.
    let status =
        unsafe { libc::sysctlbyname(c_name.as_ptr(), null_mut(), &mut size, null_mut(), 0) };
    if status != 0 || size == 0 {
        return None;
    }

    let mut buffer = vec![0u8; size];
    // SAFETY: `buffer` is at least `size` bytes long, which libc reported.
    let status = unsafe {
        libc::sysctlbyname(
            c_name.as_ptr(),
            buffer.as_mut_ptr().cast(),
            &mut size,
            null_mut(),
            0,
        )
    };
    if status != 0 {
        return None;
    }

    buffer.truncate(size);
    Some(buffer)
}

/// Reads a string-valued sysctl, trimming the trailing NUL and whitespace.
pub fn string(name: &str) -> Option<String> {
    let raw = raw(name)?;
    let text = String::from_utf8_lossy(&raw);
    let trimmed = text.trim_end_matches('\0').trim();
    if trimmed.is_empty() {
        None
    } else {
        Some(trimmed.to_string())
    }
}

/// Reads an integer sysctl of one, two, four or eight bytes.
pub fn u64(name: &str) -> Option<u64> {
    let raw = raw(name)?;
    match raw.len() {
        8 => Some(u64::from_ne_bytes(raw.try_into().ok()?)),
        4 => Some(u32::from_ne_bytes(raw.try_into().ok()?) as u64),
        2 => Some(u16::from_ne_bytes(raw.try_into().ok()?) as u64),
        1 => Some(raw[0] as u64),
        _ => None,
    }
}

/// Seconds since the Unix epoch at which the machine booted.
///
/// `kern.boottime` is a `struct timeval` on both targets; only `tv_sec` is used.
pub fn boot_time_seconds() -> Option<u64> {
    let raw = raw("kern.boottime")?;
    let bytes: [u8; 8] = raw.get(..8)?.try_into().ok()?;
    let seconds = i64::from_ne_bytes(bytes);
    if seconds > 0 {
        Some(seconds as u64)
    } else {
        None
    }
}

/// The kernel release reported by `uname(2)`.
pub fn uname_release() -> Option<String> {
    // SAFETY: `utsname` is a plain C struct that `uname` fully initialises.
    unsafe {
        let mut name: libc::utsname = std::mem::zeroed();
        if libc::uname(&mut name) != 0 {
            return None;
        }
        let release = CStr::from_ptr(name.release.as_ptr()).to_str().ok()?;
        Some(release.to_owned())
    }
}

/// The hostname reported by `uname(2)`.
pub fn uname_hostname() -> Option<String> {
    // SAFETY: as above; `nodename` is a NUL-terminated C string on success.
    unsafe {
        let mut name: libc::utsname = std::mem::zeroed();
        if libc::uname(&mut name) != 0 {
            return None;
        }
        let nodename = CStr::from_ptr(name.nodename.as_ptr()).to_str().ok()?;
        let trimmed = nodename.trim();
        if trimmed.is_empty() {
            None
        } else {
            Some(trimmed.to_owned())
        }
    }
}
