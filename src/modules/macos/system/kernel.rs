use crate::modules::sysctl;

/// The Darwin kernel release, e.g. `Darwin 24.5.0`.
pub fn get_kernel() -> Option<String> {
    let release = sysctl::uname_release()?;
    Some(format!("Darwin {release}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kernel_reports_darwin_release() {
        let value = get_kernel().expect("uname must work");
        assert!(value.starts_with("Darwin "), "unexpected kernel: {value}");
    }
}
