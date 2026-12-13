use crate::modules::sysctl;

/// The kernel release, e.g. `FreeBSD 14.1-RELEASE`.
pub fn get_kernel() -> Option<String> {
    let release = sysctl::uname_release()?;
    Some(format!("FreeBSD {release}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kernel_reports_freebsd_release() {
        let value = get_kernel().expect("uname must work");
        assert!(value.starts_with("FreeBSD "), "unexpected kernel: {value}");
    }
}
