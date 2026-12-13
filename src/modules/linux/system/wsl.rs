//! Windows Subsystem for Linux detection.
//!
//! WSL reports the Linux distro in `/etc/os-release` as usual, so the distro
//! line is correct out of the box. What a plain Linux system cannot see is the
//! Windows host behind it, so this module reports the WSL generation and the
//! Windows build (read through `cmd.exe`, cached by the `wsl` extra module).

use std::process::Command;

/// What we know about the WSL host.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WslInfo {
    /// `WSL_DISTRO_NAME`, e.g. `Ubuntu-24.04`.
    pub distro: Option<String>,
    /// 1 or 2 when the kernel marker tells us which generation runs.
    pub version: Option<u8>,
    /// Windows build number, e.g. 22631.
    pub windows_build: Option<u32>,
}

impl WslInfo {
    /// One-line description such as `Windows 11 build 22631 (WSL 2)`.
    pub fn summary(&self) -> String {
        let mut parts = Vec::new();
        if let Some(build) = self.windows_build {
            parts.push(format!("{} build {build}", windows_name(build)));
        }
        if let Some(version) = self.version {
            parts.push(format!("WSL {version}"));
        }
        if parts.is_empty() {
            return "WSL".to_string();
        }
        let mut out = parts.remove(0);
        if !parts.is_empty() {
            out.push_str(&format!(" ({})", parts.join(", ")));
        }
        out
    }
}

/// Detects WSL from the environment and the running kernel.
pub fn detect() -> Option<WslInfo> {
    let env_distro = std::env::var("WSL_DISTRO_NAME")
        .ok()
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty());
    let interop = std::env::var_os("WSL_INTEROP").is_some();

    let proc_version = std::fs::read_to_string("/proc/version").unwrap_or_default();
    let kernel = std::fs::read_to_string("/proc/sys/kernel/osrelease").unwrap_or_default();

    let mut info = detect_with(env_distro, &proc_version, &kernel, interop)?;
    info.windows_build = windows_build();
    Some(info)
}

/// Pure detection core: everything that decides *whether* we are on WSL.
pub fn detect_with(
    env_distro: Option<String>,
    proc_version: &str,
    kernel: &str,
    interop: bool,
) -> Option<WslInfo> {
    let haystack = format!("{proc_version}\n{kernel}").to_lowercase();
    let marker = haystack.contains("microsoft") || haystack.contains("wsl");
    if !marker && env_distro.is_none() && !interop {
        return None;
    }

    Some(WslInfo {
        distro: env_distro,
        version: wsl_version(&haystack),
        windows_build: None,
    })
}

/// 2 for the `microsoft-standard` kernel, 1 for the original WSL1 release.
fn wsl_version(kernel_lowercase: &str) -> Option<u8> {
    if kernel_lowercase.contains("wsl2") || kernel_lowercase.contains("microsoft-standard") {
        return Some(2);
    }
    if kernel_lowercase.contains("microsoft") {
        return Some(1);
    }
    None
}

/// Reads the Windows build number through `cmd.exe`, when the Windows
/// filesystem is reachable.
fn windows_build() -> Option<u32> {
    const CANDIDATES: &[&str] = &[
        "cmd.exe",
        "/mnt/c/Windows/System32/cmd.exe",
        "/c/Windows/System32/cmd.exe",
    ];
    for candidate in CANDIDATES {
        let Ok(output) = Command::new(candidate).args(["/c", "ver"]).output() else {
            continue;
        };
        if !output.status.success() {
            continue;
        }
        if let Some(build) = parse_ver(&String::from_utf8_lossy(&output.stdout)) {
            return Some(build);
        }
    }
    None
}

/// Parses `Microsoft Windows [Version 10.0.22631.3155]` into `22631`.
pub fn parse_ver(output: &str) -> Option<u32> {
    let start = output
        .find("[Version ")
        .map(|index| index + "[Version ".len())?;
    let rest = &output[start..];
    let version = rest.split(']').next()?;
    let build = version.split('.').nth(2)?;
    build.trim().parse().ok()
}

/// Marketing name for a Windows build number.
pub fn windows_name(build: u32) -> &'static str {
    match build {
        22000.. => "Windows 11",
        10240.. => "Windows 10",
        _ => "Windows",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_wsl_from_distro_env() {
        let info = detect_with(Some("Arch".into()), "", "", false).expect("env marker");
        assert_eq!(info.distro.as_deref(), Some("Arch"));
        assert_eq!(info.version, None);
    }

    #[test]
    fn detects_wsl_from_proc_version() {
        let info = detect_with(
            None,
            "Linux version 5.15.153.1-microsoft-standard-WSL2 (gcc ...) #1 SMP",
            "",
            false,
        )
        .expect("kernel marker");
        assert_eq!(info.version, Some(2));
        assert!(info.distro.is_none());
    }

    #[test]
    fn detects_wsl1_generation() {
        let info = detect_with(None, "Linux version 4.4.0-19041-Microsoft", "", false)
            .expect("kernel marker");
        assert_eq!(info.version, Some(1));
    }

    #[test]
    fn plain_linux_is_not_wsl() {
        assert!(
            detect_with(None, "Linux version 6.14.6-arch1-1 (linux@arch)", "", false).is_none()
        );
        assert!(
            detect_with(
                None,
                "Linux version 6.8.0-45-generic (buildd@lcy02)",
                "",
                false
            )
            .is_none()
        );
    }

    #[test]
    fn parses_cmd_ver_output() {
        assert_eq!(
            parse_ver("Microsoft Windows [Version 10.0.22631.3155]\r\n"),
            Some(22631)
        );
        assert_eq!(
            parse_ver("Microsoft Windows [Version 10.0.19045.4291]\r\n"),
            Some(19045)
        );
        assert_eq!(parse_ver("garbage"), None);
    }

    #[test]
    fn names_windows_releases() {
        assert_eq!(windows_name(22631), "Windows 11");
        assert_eq!(windows_name(26100), "Windows 11");
        assert_eq!(windows_name(19045), "Windows 10");
        assert_eq!(windows_name(9600), "Windows");
    }

    #[test]
    fn summary_reads_naturally() {
        let full = WslInfo {
            distro: Some("Ubuntu-24.04".into()),
            version: Some(2),
            windows_build: Some(22631),
        };
        assert_eq!(full.summary(), "Windows 11 build 22631 (WSL 2)");

        let partial = WslInfo {
            distro: None,
            version: Some(2),
            windows_build: None,
        };
        assert_eq!(partial.summary(), "WSL 2");
    }
}
