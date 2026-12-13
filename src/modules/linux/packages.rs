use std::path::{Path, PathBuf};
use std::process::Command;
use std::{env, fs};

use crate::modules::enums::PackageShorthand;

/// Termux keeps its `pkg` database under `$PREFIX`.
const TERMUX_PREFIX: &str = "/data/data/com.termux/files/usr";

/// Where each package manager keeps its installed-package database on this
/// machine. Fields are `None` when the manager is not present.
///
/// Probing these paths costs a handful of `stat` calls, which is why the
/// collector does not shell out or walk `PATH` per manager any more.
#[derive(Debug, Default, Clone)]
pub struct Sources {
    pub dpkg: Option<PathBuf>,
    pub pacman: Option<PathBuf>,
    pub apk: Option<PathBuf>,
    pub nix: Option<PathBuf>,
    pub guix: Option<PathBuf>,
    pub emerge: Option<PathBuf>,
    pub eopkg: Option<PathBuf>,
    pub flatpak: Vec<PathBuf>,
    pub snap: Option<PathBuf>,
    pub termux: Option<PathBuf>,
    /// `rpm` needs its own binary to enumerate the sqlite db, so this is a flag.
    pub rpm: bool,
    /// `xbps` likewise: the plist db is easier to count through `xbps-query`.
    pub xbps: bool,
}

/// Counts installed packages for every manager found on this machine.
pub fn get_packages(shorthand: PackageShorthand) -> Option<String> {
    summarize(&detect_sources(), shorthand)
}

/// Filesystem probe for every supported manager.
pub fn detect_sources() -> Sources {
    let home = env::var_os("HOME").map(PathBuf::from);
    let termux_prefix = env::var_os("PREFIX")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(TERMUX_PREFIX));
    let is_termux = env::var_os("TERMUX_VERSION").is_some();

    let mut flatpak = Vec::new();
    if let Some(home) = &home {
        flatpak.push(home.join(".local/share/flatpak/app"));
    }
    flatpak.push(PathBuf::from("/var/lib/flatpak/app"));

    let rpm_db = [
        "/var/lib/rpm/rpmdb.sqlite",
        "/var/lib/rpm/Packages",
        "/usr/lib/sysimage/rpm/rpmdb.sqlite",
    ];

    Sources {
        dpkg: existing(&["/var/lib/dpkg/status"])
            .or_else(|| is_termux.then(|| termux_prefix.join("var/lib/dpkg/status"))),
        pacman: existing(&["/var/lib/pacman/local"]),
        apk: existing(&["/lib/apk/db/installed"]),
        nix: existing(&["/nix/store"]),
        guix: existing(&["/gnu/store"]),
        emerge: existing(&["/var/db/pkg"]),
        eopkg: existing(&["/var/lib/eopkg/package"]),
        flatpak: flatpak.into_iter().filter(|path| path.is_dir()).collect(),
        snap: existing(&["/snap"]),
        termux: is_termux.then(|| termux_prefix.join("var/lib/dpkg/status")),
        rpm: rpm_db.iter().any(|path| Path::new(path).exists()),
        xbps: Path::new("/var/db/xbps").exists(),
    }
}

/// First path in `candidates` that exists.
fn existing(candidates: &[&str]) -> Option<PathBuf> {
    candidates
        .iter()
        .map(PathBuf::from)
        .find(|path| path.exists())
}

/// Formats counts collected from `sources`.
fn summarize(sources: &Sources, shorthand: PackageShorthand) -> Option<String> {
    let mut packages = 0u64;
    let mut managers = Vec::new();
    let mut names = Vec::new();

    let mut record = |count: u64, name: &'static str| {
        packages += count;
        managers.push(format!("{count} ({name})"));
        names.push(name);
    };

    // Termux's dpkg database is reported as `pkg`, its user-facing front end.
    match (&sources.termux, &sources.dpkg) {
        (Some(termux), _) => {
            if let Some(count) = count_dpkg(termux) {
                record(count, "pkg");
            }
        }
        (None, Some(dpkg)) => {
            if let Some(count) = count_dpkg(dpkg) {
                record(count, "dpkg");
            }
        }
        (None, None) => {}
    }

    if let Some(path) = &sources.pacman
        && let Some(count) = count_dirs(path)
    {
        record(count, "pacman");
    }

    if sources.rpm
        && let Some(count) = count_command("rpm", &["-qa"])
    {
        record(count, "rpm");
    }

    if !sources.flatpak.is_empty() {
        let count: u64 = sources
            .flatpak
            .iter()
            .filter_map(|path| count_dirs(path))
            .sum();
        if count > 0 {
            record(count, "flatpak");
        }
    }

    // `/snap/bin` is a directory of shims, not a snap.
    if let Some(path) = &sources.snap
        && let Ok(entries) = fs::read_dir(path)
    {
        let count = entries
            .filter_map(Result::ok)
            .filter(|entry| {
                entry.file_name() != "bin"
                    && entry.file_type().map(|kind| kind.is_dir()).unwrap_or(false)
            })
            .count() as u64;
        if count > 0 {
            record(count, "snap");
        }
    }

    if let Some(path) = &sources.apk
        && let Some(count) = count_lines_with_prefix(path, "P:")
    {
        record(count, "apk");
    }

    if let Some(path) = &sources.emerge
        && let Some(count) = count_nested_dirs(path, 2)
    {
        record(count, "emerge");
    }

    if sources.xbps
        && let Some(count) = count_command("xbps-query", &["-l"])
    {
        record(count, "xbps");
    }

    if let Some(path) = &sources.eopkg
        && let Some(count) = count_dirs(path)
    {
        record(count, "eopkg");
    }

    if let Some(path) = &sources.nix
        && let Some(count) = count_store_entries(path)
    {
        record(count, "nix");
    }

    if let Some(path) = &sources.guix
        && let Some(count) = count_store_entries(path)
    {
        record(count, "guix");
    }

    if packages == 0 {
        return None;
    }

    match shorthand {
        PackageShorthand::Off => Some(format!("{packages} total")),
        PackageShorthand::On => Some(managers.join(", ")),
        PackageShorthand::Tiny => Some(format!("{packages} ({})", names.join(", "))),
    }
}

/// Counts `Package:` records in a dpkg status file.
fn count_dpkg(path: &Path) -> Option<u64> {
    count_lines_with_prefix(path, "Package: ")
}

/// Counts lines in a file that start with `prefix` (apk's `P:` records, dpkg's
/// `Package:` stanzas).
fn count_lines_with_prefix(path: &Path, prefix: &str) -> Option<u64> {
    let contents = fs::read_to_string(path).ok()?;
    Some(
        contents
            .lines()
            .filter(|line| line.starts_with(prefix))
            .count() as u64,
    )
}

/// Counts subdirectories of `path` (pacman's local db, flatpak apps, snaps,
/// eopkg packages).
fn count_dirs(path: &Path) -> Option<u64> {
    let entries = fs::read_dir(path).ok()?;
    Some(
        entries
            .filter_map(Result::ok)
            .filter(|entry| entry.file_type().map(|kind| kind.is_dir()).unwrap_or(false))
            .count() as u64,
    )
}

/// Counts directories `depth` levels below `path` (Gentoo's `/var/db/pkg`).
fn count_nested_dirs(path: &Path, depth: usize) -> Option<u64> {
    if depth == 0 {
        return count_dirs(path);
    }
    let entries = fs::read_dir(path).ok()?;
    let mut total = 0u64;
    for entry in entries.filter_map(Result::ok) {
        if !entry.file_type().map(|kind| kind.is_dir()).unwrap_or(false) {
            continue;
        }
        // Files at the last level count as one package each.
        total += match depth {
            1 => 1,
            _ => count_nested_dirs(&entry.path(), depth - 1).unwrap_or(0),
        };
    }
    Some(total)
}

/// Counts store paths in a Nix/Guix store directory.
///
/// Both stores hard-link every dependency, so the count describes the store
/// rather than the user's profile; that is what other fetch tools report too.
fn count_store_entries(path: &Path) -> Option<u64> {
    let entries = fs::read_dir(path).ok()?;
    Some(
        entries
            .filter_map(Result::ok)
            .filter(|entry| {
                let name = entry.file_name();
                !name.to_string_lossy().starts_with('.')
            })
            .count() as u64,
    )
}

/// Counts the output lines of a manager's list command (`rpm -qa`,
/// `xbps-query -l`).
fn count_command(program: &str, args: &[&str]) -> Option<u64> {
    let output = Command::new(program).args(args).output().ok()?;
    if !output.status.success() {
        return None;
    }
    let stdout = String::from_utf8_lossy(&output.stdout);
    let count = stdout
        .lines()
        .filter(|line| !line.trim().is_empty())
        .count() as u64;
    (count > 0).then_some(count)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn scratch(label: &str) -> PathBuf {
        let unique = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let dir = env::temp_dir().join(format!("infors_packages_{label}_{unique}"));
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn status_file(dir: &Path) -> PathBuf {
        let path = dir.join("status");
        fs::write(
            &path,
            "Package: bash\nStatus: install ok installed\n\nPackage: zsh\nStatus: install ok installed\n",
        )
        .unwrap();
        path
    }

    #[test]
    fn counts_dpkg_stanzas() {
        let dir = scratch("dpkg");
        let status = status_file(&dir);
        let sources = Sources {
            dpkg: Some(status),
            ..Sources::default()
        };
        assert_eq!(
            summarize(&sources, PackageShorthand::Tiny),
            Some("2 (dpkg)".to_string())
        );
        assert_eq!(
            summarize(&sources, PackageShorthand::Off),
            Some("2 total".to_string())
        );
        assert_eq!(
            summarize(&sources, PackageShorthand::On),
            Some("2 (dpkg)".to_string())
        );
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn termux_dpkg_is_reported_as_pkg() {
        let dir = scratch("termux");
        let status = status_file(&dir);
        let sources = Sources {
            dpkg: Some(status.clone()),
            termux: Some(status),
            ..Sources::default()
        };
        assert_eq!(
            summarize(&sources, PackageShorthand::On),
            Some("2 (pkg)".to_string())
        );
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn counts_pacman_style_dirs_and_nested_emerge_dirs() {
        let dir = scratch("dirs");
        let local = dir.join("local");
        fs::create_dir_all(local.join("bash-5.2")).unwrap();
        fs::create_dir_all(local.join("zsh-5.9")).unwrap();
        fs::write(local.join("ALPM_DB_VERSION"), "").unwrap();

        let emerge = dir.join("pkg");
        fs::create_dir_all(emerge.join("app-shells").join("bash")).unwrap();
        fs::create_dir_all(emerge.join("app-shells").join("zsh")).unwrap();

        let sources = Sources {
            pacman: Some(local),
            emerge: Some(emerge),
            ..Sources::default()
        };
        assert_eq!(
            summarize(&sources, PackageShorthand::On),
            Some("2 (pacman), 2 (emerge)".to_string())
        );
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn sums_flatpak_installations() {
        let dir = scratch("flatpak");
        let system = dir.join("system");
        fs::create_dir_all(system.join("org.example.One")).unwrap();
        let user = dir.join("user");
        fs::create_dir_all(user.join("org.example.Two")).unwrap();
        fs::create_dir_all(user.join("org.example.Three")).unwrap();

        let sources = Sources {
            flatpak: vec![system, user],
            ..Sources::default()
        };
        assert_eq!(
            summarize(&sources, PackageShorthand::Tiny),
            Some("3 (flatpak)".to_string())
        );
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn returns_none_without_any_manager() {
        let sources = Sources::default();
        assert!(summarize(&sources, PackageShorthand::Off).is_none());
    }

    #[test]
    fn counts_apk_records_and_store_entries() {
        let dir = scratch("apk");
        let apk = dir.join("installed");
        fs::write(&apk, "C:Q1abc=\nP:musl\nV:1.2.5\n\nC:Q1def=\nP:busybox\n").unwrap();
        let store = dir.join("store");
        fs::create_dir_all(store.join("abc-bash")).unwrap();
        fs::create_dir_all(store.join("def-zsh")).unwrap();
        fs::write(store.join(".links"), "").unwrap();

        let sources = Sources {
            apk: Some(apk),
            nix: Some(store.clone()),
            guix: Some(store),
            ..Sources::default()
        };
        assert_eq!(
            summarize(&sources, PackageShorthand::On),
            Some("2 (apk), 2 (nix), 2 (guix)".to_string())
        );
        fs::remove_dir_all(dir).unwrap();
    }
}
