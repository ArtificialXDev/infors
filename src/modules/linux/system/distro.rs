//! Distro detection, table-driven off `/etc/os-release`.
//!
//! The release file is parsed into [`Release`], the id is resolved against the
//! canonical [`crate::modules::distros::DISTROS`] table with an `ID_LIKE`
//! fallback chain, and the display string is built from the parsed fields.
//! Anything the table does not know resolves to the generic entry, which
//! renders the Tux logo next to the release's own pretty name.

use std::fs;
use std::path::Path;

use crate::modules::ascii;
use crate::modules::distros::{self, Distro, Model};
use crate::modules::enums::DistroDisplay;
use crate::modules::linux::system::wsl;

/// Release files, in the order systemd's os-release(5) recommends looking.
const RELEASE_FILES: &[&str] = &[
    "/etc/os-release",
    "/usr/lib/os-release",
    "/etc/lsb-release",
    "/etc/openwrt_release",
];

/// Termux keeps its own os-release under `$PREFIX`.
const TERMUX_RELEASE: &str = "/data/data/com.termux/files/usr/etc/os-release";

/// The os-release fields this crate cares about.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Release {
    pub id: String,
    pub id_like: Vec<String>,
    pub name: Option<String>,
    pub pretty_name: Option<String>,
    pub version: Option<String>,
    pub version_id: Option<String>,
    pub codename: Option<String>,
    pub description: Option<String>,
}

impl Release {
    /// Best human-readable name: `NAME`, then `PRETTY_NAME`, then the lsb
    /// description.
    fn display_name(&self) -> Option<String> {
        self.name
            .clone()
            .or_else(|| self.pretty_name.clone())
            .or_else(|| self.description.clone())
            .filter(|name| !name.trim().is_empty())
    }
}

/// A detected distro: the parsed release plus the table entry it resolves to.
#[derive(Debug, Clone)]
pub struct DistroInfo {
    pub release: Release,
    pub distro: &'static Distro,
    /// False when nothing matched and the generic entry is in use.
    pub identified: bool,
    pub wsl: Option<wsl::WslInfo>,
}

impl DistroInfo {
    /// Logo key for the bundled ASCII art: the distro's own art, else the
    /// nearest ancestor that has some, else the generic Tux.
    pub fn logo_id(&self) -> &'static str {
        for id in distros::chain(self.distro) {
            if ascii::has_builtin_logo(id) {
                return id;
            }
        }
        "generic"
    }

    /// Name shown in the distro line.
    pub fn name(&self) -> String {
        if let Some(name) = self.release.display_name() {
            return name;
        }
        if let Some(wsl) = &self.wsl
            && let Some(name) = &wsl.distro
        {
            return name.clone();
        }
        self.distro.name.to_string()
    }

    /// Version string, falling back to the first numeric token of the release
    /// description (lsb-release ships no `VERSION_ID`).
    pub fn version(&self) -> Option<String> {
        self.release
            .version_id
            .clone()
            .or_else(|| self.release.version.clone())
            .or_else(|| {
                [
                    self.release.pretty_name.as_ref(),
                    self.release.description.as_ref(),
                ]
                .into_iter()
                .flatten()
                .find_map(|text| {
                    text.split_whitespace()
                        .find(|word| word.starts_with(|c: char| c.is_ascii_digit()))
                        .map(str::to_string)
                })
            })
    }

    /// Release model: the table default, overridden by keywords shipped in the
    /// release text (Rawhide, sid, Tumbleweed, LTS…).
    pub fn model(&self) -> Model {
        let haystack = format!(
            "{} {} {} {} {}",
            self.name().to_lowercase(),
            self.release
                .pretty_name
                .as_deref()
                .unwrap_or_default()
                .to_lowercase(),
            self.release
                .version
                .as_deref()
                .unwrap_or_default()
                .to_lowercase(),
            self.release
                .codename
                .as_deref()
                .unwrap_or_default()
                .to_lowercase(),
            self.release.id_like.join(" ").to_lowercase()
        );
        let tokens: Vec<&str> = haystack
            .split(|ch: char| !ch.is_ascii_alphanumeric())
            .filter(|token| !token.is_empty())
            .collect();
        let has = |word: &str| tokens.contains(&word);

        if has("rawhide") || has("testing") || has("sid") {
            return Model::Testing;
        }
        if has("rolling") || has("tumbleweed") || has("unstable") || has("snapshot") {
            return Model::Rolling;
        }
        if has("lts") {
            return Model::Lts;
        }
        if has("stable") {
            return Model::Stable;
        }
        self.distro.model
    }

    /// Formats the distro line, honouring `--distro-display`.
    ///
    /// Unidentified distros show their `PRETTY_NAME` verbatim so the Tux logo is
    /// never paired with a truncated or invented name. The version is dropped
    /// from the line when the chosen name already contains it.
    pub fn display(&self, format: DistroDisplay) -> String {
        let name = if self.identified {
            self.name()
        } else {
            self.release
                .pretty_name
                .clone()
                .or_else(|| self.release.description.clone())
                .unwrap_or_else(|| self.name())
        };
        let version = match self.version() {
            Some(version) if !name.contains(&version) => version,
            _ => String::new(),
        };
        let model = self.model().as_str().to_string();
        let arch = std::env::consts::ARCH;

        match format {
            DistroDisplay::Name => name,
            DistroDisplay::NameVersion => join(&[&name, &version]),
            DistroDisplay::NameArch => join(&[&name, arch]),
            DistroDisplay::NameModel => join(&[&name, &model]),
            DistroDisplay::NameModelVersion => join(&[&name, &model, &version]),
            DistroDisplay::NameModelArch => join(&[&name, &model, arch]),
            DistroDisplay::NameModelVersionArch => join(&[&name, &model, &version, arch]),
        }
    }
}

fn join(parts: &[&str]) -> String {
    parts
        .iter()
        .map(|part| part.trim())
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}

/// Parses os-release / lsb-release contents.
///
/// Follows os-release(5): `KEY=VALUE` lines, `#` comments, optional single or
/// double quotes, and backslash escapes inside double quotes.
pub fn parse_release(contents: &str) -> Release {
    let mut release = Release::default();

    for line in contents.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') || !line.contains('=') {
            continue;
        }
        let Some((key, raw)) = line.split_once('=') else {
            continue;
        };
        let value = unquote(raw.trim());
        if value.is_empty() {
            continue;
        }
        match key.trim() {
            "ID" => release.id = value.to_lowercase(),
            "ID_LIKE" => {
                release.id_like = value
                    .split_whitespace()
                    .map(|part| part.to_lowercase())
                    .collect()
            }
            "NAME" => release.name = Some(value),
            "PRETTY_NAME" => release.pretty_name = Some(value),
            "VERSION" => release.version = Some(value),
            "VERSION_ID" => release.version_id = Some(value),
            "VERSION_CODENAME" | "UBUNTU_CODENAME" => release.codename = Some(value),
            "DISTRIB_DESCRIPTION" => release.description = Some(value),
            // Tails ships a product name instead of a usable NAME.
            "TAILS_PRODUCT_NAME" => release.name = Some(value),
            // lsb-release files carry the id and version under DISTRIB_*.
            "DISTRIB_ID" => release.id = value.to_lowercase(),
            "DISTRIB_RELEASE" => release.version_id = Some(value),
            _ => {}
        }
    }

    release
}

/// Strips matching quotes and resolves the escapes os-release allows.
fn unquote(value: &str) -> String {
    let bytes = value.as_bytes();
    if bytes.len() >= 2 {
        let (first, last) = (bytes[0], bytes[bytes.len() - 1]);
        if first == last && (first == b'"' || first == b'\'') {
            let inner = &value[1..value.len() - 1];
            return unescape(inner);
        }
    }
    value.to_string()
}

fn unescape(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    let mut chars = value.chars();
    while let Some(ch) = chars.next() {
        if ch != '\\' {
            out.push(ch);
            continue;
        }
        match chars.next() {
            Some('n') => out.push('\n'),
            Some('t') => out.push('\t'),
            Some('r') => out.push('\r'),
            Some(next @ ('"' | '\'' | '\\' | '$' | '`')) => out.push(next),
            Some(other) => {
                out.push('\\');
                out.push(other);
            }
            None => out.push('\\'),
        }
    }
    out
}

/// Resolves already-parsed fields into a table entry.
///
/// `detected` is the optional WSL report, used only to name an otherwise
/// anonymous release (for example a distro that ships no `PRETTY_NAME`).
pub fn resolve_release(release: Release, wsl: Option<wsl::WslInfo>) -> DistroInfo {
    let name = release.display_name().unwrap_or_default();
    let identified = distros::canonical(&release.id).is_some();
    let distro = distros::resolve(&release.id, &release.id_like, &name);

    DistroInfo {
        release,
        distro,
        identified,
        wsl,
    }
}

/// Detects the running distro from the release files on disk.
pub fn detect() -> DistroInfo {
    let wsl = wsl::detect();
    let mut contents = None;

    let mut files: Vec<&str> = RELEASE_FILES.to_vec();
    if std::env::var_os("TERMUX_VERSION").is_some() {
        files.insert(0, TERMUX_RELEASE);
    }

    for path in files {
        if Path::new(path).exists()
            && let Ok(data) = fs::read_to_string(path)
            && data.contains('=')
        {
            contents = Some(data);
            break;
        }
    }

    let release = match contents {
        Some(contents) => parse_release(&contents),
        None => Release::default(),
    };

    resolve_release(release, wsl)
}

/// The distro formatted according to `format`, as shown by the `distro` module.
pub fn get_distro(format: DistroDisplay) -> String {
    detect().display(format)
}

/// Canonical logo key for the running distro (`auto` ASCII art).
pub fn get_logo_id() -> &'static str {
    static CACHE: std::sync::OnceLock<&'static str> = std::sync::OnceLock::new();
    CACHE.get_or_init(|| detect().logo_id())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixture(name: &str) -> Release {
        let path = format!(
            "{}/tests/fixtures/os-release/{name}",
            env!("CARGO_MANIFEST_DIR")
        );
        let contents = fs::read_to_string(&path).unwrap_or_else(|err| panic!("{path}: {err}"));
        parse_release(&contents)
    }

    fn info(name: &str) -> DistroInfo {
        resolve_release(fixture(name), None)
    }

    #[test]
    fn parses_quoted_and_escaped_values() {
        let release = parse_release(
            r#"# comment
NAME="Arch Linux"
ID=arch
ID_LIKE="arch linux"
PRETTY_NAME="Arch \"Rolling\" Linux"
VERSION_CODENAME='rolling'
"#,
        );
        assert_eq!(release.name.as_deref(), Some("Arch Linux"));
        assert_eq!(release.id, "arch");
        assert_eq!(release.id_like, vec!["arch", "linux"]);
        assert_eq!(
            release.pretty_name.as_deref(),
            Some("Arch \"Rolling\" Linux")
        );
        assert_eq!(release.codename.as_deref(), Some("rolling"));
    }

    #[test]
    fn parses_arch() {
        let info = info("arch.conf");
        assert_eq!(info.logo_id(), "arch");
        assert_eq!(info.name(), "Arch Linux");
        assert_eq!(info.model().as_str(), "Rolling");
        assert!(info.identified);
    }

    #[test]
    fn parses_ubuntu_with_codename_and_version() {
        let info = info("ubuntu.conf");
        assert_eq!(info.logo_id(), "ubuntu");
        assert_eq!(info.version().as_deref(), Some("24.04"));
        assert_eq!(info.model().as_str(), "LTS");
        assert_eq!(
            info.display(DistroDisplay::NameModelVersion),
            "Ubuntu LTS 24.04"
        );
    }

    #[test]
    fn fallback_linuxmint_to_ubuntu_to_debian() {
        let info = info("linuxmint.conf");
        assert_eq!(info.logo_id(), "linuxmint");
        let chain = distros::chain(info.distro);
        assert_eq!(chain, vec!["linuxmint", "ubuntu", "debian"]);
        assert_eq!(info.name(), "Linux Mint");
        assert_eq!(info.display(DistroDisplay::NameVersion), "Linux Mint 22.1");
    }

    #[test]
    fn fallback_endeavouros_and_garuda_to_arch() {
        for (file, id) in [
            ("endeavouros.conf", "endeavouros"),
            ("garuda.conf", "garuda"),
            ("cachyos.conf", "cachyos"),
        ] {
            let info = info(file);
            assert_eq!(info.logo_id(), id, "{file}");
            assert!(distros::chain(info.distro).contains(&"arch"), "{file}");
            assert_eq!(info.model().as_str(), "Rolling", "{file}");
        }
    }

    #[test]
    fn fallback_nobara_to_fedora_and_rocky_to_rhel() {
        let nobara = info("nobara.conf");
        assert_eq!(nobara.logo_id(), "nobara");
        assert_eq!(distros::chain(nobara.distro), vec!["nobara", "fedora"]);

        let rocky = info("rocky.conf");
        assert_eq!(rocky.logo_id(), "rocky");
        assert_eq!(distros::chain(rocky.distro), vec!["rocky", "rhel"]);
    }

    #[test]
    fn fallback_uses_id_like_when_id_is_unknown() {
        let info = info("unknown-arch-fork.conf");
        assert_eq!(info.logo_id(), "arch");
        assert!(!info.identified, "the fork itself is not in the table");
        assert_eq!(info.name(), "UltraOS");
        assert_eq!(info.display(DistroDisplay::Name), "UltraOS 3.1");
    }

    #[test]
    fn unknown_distro_uses_tux_and_shows_pretty_name() {
        let info = info("unknown.conf");
        assert_eq!(info.logo_id(), "generic");
        assert!(!info.identified);
        assert_eq!(info.name(), "NebulaOS");
        assert_eq!(info.version().as_deref(), Some("7.2"));
        assert_eq!(info.model().as_str(), "Stable");
        assert_eq!(
            info.display(DistroDisplay::NameVersion),
            "NebulaOS 7.2 (Quasar)"
        );
        assert_eq!(info.display(DistroDisplay::Name), "NebulaOS 7.2 (Quasar)");
    }

    #[test]
    fn empty_release_file_falls_back_safely() {
        let info = resolve_release(parse_release(""), None);
        assert_eq!(info.logo_id(), "generic");
        assert_eq!(info.name(), "Linux");
        assert!(!info.identified);
        let info = resolve_release(parse_release("just some junk\n"), None);
        assert_eq!(info.name(), "Linux");
    }

    #[test]
    fn distro_without_pretty_name_still_displays() {
        let release = parse_release("ID=alpine\nVERSION_ID=3.20\n");
        let info = resolve_release(release, None);
        assert_eq!(info.name(), "Alpine Linux");
        assert_eq!(
            info.display(DistroDisplay::NameVersion),
            "Alpine Linux 3.20"
        );
    }

    #[test]
    fn lsb_release_is_understood() {
        let release = parse_release(
            "DISTRIB_ID=Ubuntu\nDISTRIB_RELEASE=22.04\nDISTRIB_CODENAME=jammy\nDISTRIB_DESCRIPTION=\"Ubuntu 22.04.4 LTS\"\n",
        );
        let info = resolve_release(release, None);
        assert_eq!(info.logo_id(), "ubuntu");
        assert_eq!(info.name(), "Ubuntu 22.04.4 LTS");
        assert_eq!(info.version().as_deref(), Some("22.04"));
    }

    #[test]
    fn testing_keywords_override_the_table_model() {
        let release = parse_release(
            "ID=debian\nNAME=\"Debian GNU/Linux\"\nPRETTY_NAME=\"Debian GNU/Linux trixie/sid\"\n",
        );
        assert_eq!(resolve_release(release, None).model().as_str(), "Testing");

        let release = parse_release(
            "ID=fedora\nNAME=\"Fedora Linux\"\nPRETTY_NAME=\"Fedora Linux 42 (Rawhide)\"\n",
        );
        assert_eq!(resolve_release(release, None).model().as_str(), "Testing");

        let release = parse_release(
            "ID=opensuse-tumbleweed\nNAME=\"openSUSE Tumbleweed\"\nPRETTY_NAME=\"openSUSE Tumbleweed\"\n",
        );
        assert_eq!(resolve_release(release, None).model().as_str(), "Rolling");
    }

    #[test]
    fn wsl_distro_name_used_when_release_is_anonymous() {
        let wsl = wsl::WslInfo {
            distro: Some("Ubuntu-24.04".into()),
            version: Some(2),
            windows_build: None,
        };
        let info = resolve_release(parse_release(""), Some(wsl));
        assert_eq!(info.name(), "Ubuntu-24.04");
    }

    #[test]
    fn every_covered_distro_has_a_fixture_that_resolves() {
        let expected = [
            ("arch.conf", "arch"),
            ("debian.conf", "debian"),
            ("ubuntu.conf", "ubuntu"),
            ("fedora.conf", "fedora"),
            ("rhel.conf", "rhel"),
            ("centos.conf", "centos"),
            ("almalinux.conf", "almalinux"),
            ("rocky.conf", "rocky"),
            ("opensuse-leap.conf", "opensuse-leap"),
            ("opensuse-tumbleweed.conf", "opensuse-tumbleweed"),
            ("sles.conf", "sles"),
            ("alpine.conf", "alpine"),
            ("nixos.conf", "nixos"),
            ("gentoo.conf", "gentoo"),
            ("void.conf", "void"),
            ("slackware.conf", "slackware"),
            ("linuxmint.conf", "linuxmint"),
            ("pop.conf", "pop"),
            ("elementary.conf", "elementary"),
            ("zorin.conf", "zorin"),
            ("kali.conf", "kali"),
            ("parrot.conf", "parrot"),
            ("raspbian.conf", "raspbian"),
            ("manjaro.conf", "manjaro"),
            ("endeavouros.conf", "endeavouros"),
            ("garuda.conf", "garuda"),
            ("cachyos.conf", "cachyos"),
            ("artix.conf", "artix"),
            ("amzn.conf", "amzn"),
            ("oracle.conf", "oracle"),
            ("clear-linux.conf", "clear-linux"),
            ("solus.conf", "solus"),
            ("mx.conf", "mx"),
            ("deepin.conf", "deepin"),
            ("kde-neon.conf", "kde-neon"),
            ("nobara.conf", "nobara"),
            ("steamos.conf", "steamos"),
            ("bazzite.conf", "bazzite"),
            ("asahi.conf", "asahi"),
            ("guix.conf", "guix"),
            ("termux.conf", "termux"),
            ("android.conf", "android"),
        ];
        for (file, id) in expected {
            let info = info(file);
            assert_eq!(info.logo_id(), id, "{file}");
            assert!(info.identified, "{file} should resolve to a table entry");
        }
    }
}
