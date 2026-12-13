use std::ffi::{CStr, CString};

use crate::modules::{
    enums::{DiskDisplay, DiskSubtitle},
    parsers,
};

const DEFAULT_MOUNTS: [&str; 2] = ["/", "/System/Volumes/Data"];

pub fn get_disks(
    subtitle_mode: DiskSubtitle,
    display_mode: DiskDisplay,
    paths: Option<Vec<&str>>,
) -> Option<Vec<(String, String)>> {
    let mounts: Vec<String> = match paths {
        Some(paths) => paths.into_iter().map(str::to_string).collect(),
        None => DEFAULT_MOUNTS
            .iter()
            .filter(|mount| std::path::Path::new(mount).exists())
            .map(|mount| (*mount).to_string())
            .collect(),
    };
    if mounts.is_empty() {
        return None;
    }

    let mut results: Vec<(String, String)> = Vec::new();
    let mut seen: Vec<(u64, u64)> = Vec::new();

    for mount in &mounts {
        let Some((device, used, total)) = volume_usage(mount) else {
            continue;
        };

        // `/` and `/System/Volumes/Data` share one APFS container and report
        // the same capacity; only the first volume is shown.
        if seen.contains(&(used, total)) {
            continue;
        }
        seen.push((used, total));

        results.push((
            parsers::disk_label(&device, mount, subtitle_mode),
            parsers::disk_value(used, total, display_mode),
        ));
    }

    if results.is_empty() {
        None
    } else {
        Some(results)
    }
}

fn volume_usage(mount: &str) -> Option<(String, u64, u64)> {
    let c_mount = CString::new(mount).ok()?;

    // SAFETY: `statfs` fills the zeroed buffer on success and only reads the
    // NUL-terminated path.
    let mut buffer: libc::statfs = unsafe { std::mem::zeroed() };
    if unsafe { libc::statfs(c_mount.as_ptr(), &mut buffer) } != 0 {
        return None;
    }

    let block_size = buffer.f_bsize as u64;
    let total = buffer.f_blocks.saturating_mul(block_size);
    if total == 0 {
        return None;
    }
    let free = buffer.f_bfree.saturating_mul(block_size);
    let used = total.saturating_sub(free);

    // SAFETY: `f_mntfromname` is a NUL-terminated array in the filled struct.
    let device = unsafe { CStr::from_ptr(buffer.f_mntfromname.as_ptr()) }
        .to_string_lossy()
        .into_owned();

    Some((device, used, total))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn root_volume_is_reported() {
        let disks = get_disks(DiskSubtitle::Dir, DiskDisplay::InfoBar, None);
        let disks = disks.expect("the root volume must be readable");
        assert!(!disks.is_empty());
        for (label, value) in disks {
            assert!(!label.trim().is_empty());
            assert!(value.contains('/'), "unexpected disk value: {value}");
        }
    }

    #[test]
    fn missing_volume_yields_none() {
        assert!(
            get_disks(
                DiskSubtitle::Dir,
                DiskDisplay::Info,
                Some(vec!["/no/such/mount"])
            )
            .is_none()
        );
    }
}
