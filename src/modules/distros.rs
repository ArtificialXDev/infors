//! The canonical distro table.
//!
//! One entry per supported distribution family. Every entry carries the
//! canonical id (also the key for the bundled logo and color palette), the
//! upstream family it inherits from, and how its release stream is described.
//! Detection in `modules::linux::system::distro`, logo lookup in
//! `modules::ascii`, and `--ascii_distro` alias resolution all read this table,
//! so adding a distro is a one-line change here plus its art.

// Windows keeps its own detection; only id/alias normalisation is used there.
#![cfg_attr(not(target_os = "linux"), allow(dead_code))]

/// How a distro's release stream is described in the `model` field.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Model {
    Rolling,
    Stable,
    Lts,
    Testing,
}

impl Model {
    pub fn as_str(self) -> &'static str {
        match self {
            Model::Rolling => "Rolling",
            Model::Stable => "Stable",
            Model::Lts => "LTS",
            Model::Testing => "Testing",
        }
    }
}

/// One supported distribution.
#[derive(Debug)]
pub struct Distro {
    /// Canonical id: matches `ID` in os-release where possible, and is the key
    /// for the bundled ASCII logo and color palette.
    pub id: &'static str,
    /// Human name, used when os-release has no usable `NAME`.
    pub name: &'static str,
    /// Upstream family this distro derives from. Drives the `ID_LIKE` chain.
    pub parent: Option<&'static str>,
    /// Default release model; keywords in the release text can override it.
    pub model: Model,
}

const fn d(
    id: &'static str,
    name: &'static str,
    parent: Option<&'static str>,
    model: Model,
) -> Distro {
    Distro {
        id,
        name,
        parent,
        model,
    }
}

use Model::{Lts, Rolling, Stable};

/// Every supported distro, in the order shown by the coverage test.
pub static DISTROS: &[Distro] = &[
    // Arch family
    d("arch", "Arch Linux", None, Rolling),
    d("artix", "Artix Linux", Some("arch"), Rolling),
    d("cachyos", "CachyOS", Some("arch"), Rolling),
    d("endeavouros", "EndeavourOS", Some("arch"), Rolling),
    d("garuda", "Garuda Linux", Some("arch"), Rolling),
    d("manjaro", "Manjaro", Some("arch"), Rolling),
    d("omarchy", "Omarchy", Some("arch"), Rolling),
    d("steamos", "SteamOS", Some("arch"), Stable),
    // Debian family
    d("debian", "Debian", None, Stable),
    d("ubuntu", "Ubuntu", Some("debian"), Lts),
    d("edubuntu", "Edubuntu", Some("ubuntu"), Lts),
    d("kubuntu", "Kubuntu", Some("ubuntu"), Lts),
    d("kde-neon", "KDE neon", Some("ubuntu"), Lts),
    d("lubuntu", "Lubuntu", Some("ubuntu"), Lts),
    d("ubuntu-budgie", "Ubuntu Budgie", Some("ubuntu"), Lts),
    d("ubuntu-kylin", "Ubuntu Kylin", Some("ubuntu"), Lts),
    d("ubuntu-mate", "Ubuntu MATE", Some("ubuntu"), Lts),
    d("ubuntu-studio", "Ubuntu Studio", Some("ubuntu"), Lts),
    d("ubuntu-unity", "Ubuntu Unity", Some("ubuntu"), Lts),
    d("xubuntu", "Xubuntu", Some("ubuntu"), Lts),
    d("linuxmint", "Linux Mint", Some("ubuntu"), Lts),
    d("pop", "Pop!_OS", Some("ubuntu"), Lts),
    d("elementary", "elementary OS", Some("ubuntu"), Lts),
    d("zorin", "Zorin OS", Some("ubuntu"), Lts),
    d("deepin", "deepin", Some("debian"), Stable),
    d("kali", "Kali Linux", Some("debian"), Rolling),
    d("mx", "MX Linux", Some("debian"), Stable),
    d("parrot", "Parrot OS", Some("debian"), Rolling),
    d("raspbian", "Raspberry Pi OS", Some("debian"), Stable),
    // Fedora family
    d("fedora", "Fedora Linux", None, Stable),
    d("asahi", "Fedora Asahi Remix", Some("fedora"), Rolling),
    d("bazzite", "Bazzite", Some("fedora"), Stable),
    d("nobara", "Nobara Linux", Some("fedora"), Stable),
    // RHEL family
    d("rhel", "Red Hat Enterprise Linux", None, Stable),
    d("almalinux", "AlmaLinux", Some("rhel"), Stable),
    d("amzn", "Amazon Linux", Some("rhel"), Stable),
    d("centos", "CentOS Stream", Some("rhel"), Stable),
    d("oracle", "Oracle Linux", Some("rhel"), Stable),
    d("rocky", "Rocky Linux", Some("rhel"), Stable),
    // SUSE family
    d("opensuse", "openSUSE", None, Rolling),
    d("opensuse-leap", "openSUSE Leap", Some("opensuse"), Stable),
    d(
        "opensuse-tumbleweed",
        "openSUSE Tumbleweed",
        Some("opensuse"),
        Rolling,
    ),
    d("sles", "SUSE Linux Enterprise", Some("opensuse"), Stable),
    // Independent
    d("alpine", "Alpine Linux", None, Stable),
    d("clear-linux", "Clear Linux OS", None, Rolling),
    d("gentoo", "Gentoo Linux", None, Rolling),
    d("guix", "Guix System", None, Rolling),
    d("nixos", "NixOS", None, Rolling),
    d("slackware", "Slackware", None, Stable),
    d("solus", "Solus", None, Rolling),
    d("void", "Void Linux", None, Rolling),
    // Android
    d("android", "Android", None, Rolling),
    d("termux", "Termux", Some("android"), Rolling),
    // Fallback: no distro identity, rendered with the generic Tux logo
    d("generic", "Linux", None, Stable),
];

/// The fallback entry used when nothing in the table matches.
pub fn generic() -> &'static Distro {
    DISTROS
        .iter()
        .find(|distro| distro.id == "generic")
        .expect("the distro table always ends with a generic entry")
}

/// Spoken and written variants of a distro id accepted by `--ascii_distro`
/// and matched against `NAME` when `ID` is missing.
static ALIASES: &[(&str, &str)] = &[
    ("alma", "almalinux"),
    ("almalinux", "almalinux"),
    ("alpine linux", "alpine"),
    ("amazon", "amzn"),
    ("amazon linux", "amzn"),
    ("amazonlinux", "amzn"),
    ("android", "android"),
    ("arch", "arch"),
    ("arch linux", "arch"),
    ("archlinux", "arch"),
    ("artix", "artix"),
    ("artix linux", "artix"),
    ("asahi", "asahi"),
    ("asahi linux", "asahi"),
    ("bazzite", "bazzite"),
    ("cachy", "cachyos"),
    ("cachy os", "cachyos"),
    ("cachyos", "cachyos"),
    ("centos", "centos"),
    ("centos stream", "centos"),
    ("clear", "clear-linux"),
    ("clear linux", "clear-linux"),
    ("clear linux os", "clear-linux"),
    ("clear-linux-os", "clear-linux"),
    ("clearlinux", "clear-linux"),
    ("deepin", "deepin"),
    ("debian", "debian"),
    ("debian gnu/linux", "debian"),
    ("edubuntu", "edubuntu"),
    ("elementary", "elementary"),
    ("elementary os", "elementary"),
    ("endeavour", "endeavouros"),
    ("endeavour os", "endeavouros"),
    ("endeavouros", "endeavouros"),
    ("fedora", "fedora"),
    ("fedora linux", "fedora"),
    ("garuda", "garuda"),
    ("garuda linux", "garuda"),
    ("gentoo", "gentoo"),
    ("gentoo linux", "gentoo"),
    ("gnu/guix", "guix"),
    ("guix", "guix"),
    ("guix system", "guix"),
    ("kali", "kali"),
    ("kali linux", "kali"),
    ("kde", "kde-neon"),
    ("kde neon", "kde-neon"),
    ("kdeneon", "kde-neon"),
    ("kubuntu", "kubuntu"),
    ("leap", "opensuse-leap"),
    ("linux mint", "linuxmint"),
    ("linuxmint", "linuxmint"),
    ("lubuntu", "lubuntu"),
    ("manjaro", "manjaro"),
    ("manjaro linux", "manjaro"),
    ("mint", "linuxmint"),
    ("mx", "mx"),
    ("mx linux", "mx"),
    ("neon", "kde-neon"),
    ("nixos", "nixos"),
    ("nobara", "nobara"),
    ("nobara linux", "nobara"),
    ("ol", "oracle"),
    ("omarchy", "omarchy"),
    ("opensuse", "opensuse"),
    ("opensuse leap", "opensuse-leap"),
    ("opensuse tumbleweed", "opensuse-tumbleweed"),
    ("oracle", "oracle"),
    ("oracle linux", "oracle"),
    ("oraclelinux", "oracle"),
    ("parrot", "parrot"),
    ("parrot os", "parrot"),
    ("pop", "pop"),
    ("pop os", "pop"),
    ("pop!_os", "pop"),
    ("popos", "pop"),
    ("raspbian", "raspbian"),
    ("raspberry pi os", "raspbian"),
    ("raspios", "raspbian"),
    ("red hat", "rhel"),
    ("red hat enterprise linux", "rhel"),
    ("redhat", "rhel"),
    ("rhel", "rhel"),
    ("rocky", "rocky"),
    ("rocky linux", "rocky"),
    ("rockylinux", "rocky"),
    ("rpi", "raspbian"),
    ("slackware", "slackware"),
    ("slackware64", "slackware"),
    ("sled", "sles"),
    ("sles", "sles"),
    ("solus", "solus"),
    ("solus os", "solus"),
    ("steam os", "steamos"),
    ("steamos", "steamos"),
    ("suse", "sles"),
    ("suse linux", "sles"),
    ("suse linux enterprise", "sles"),
    ("termux", "termux"),
    ("tumbleweed", "opensuse-tumbleweed"),
    ("tux", "generic"),
    ("ubuntu", "ubuntu"),
    ("ubuntu budgie", "ubuntu-budgie"),
    ("ubuntu kylin", "ubuntu-kylin"),
    ("ubuntu mate", "ubuntu-mate"),
    ("ubuntu studio", "ubuntu-studio"),
    ("ubuntu unity", "ubuntu-unity"),
    ("void", "void"),
    ("void linux", "void"),
    ("xubuntu", "xubuntu"),
    ("zorin", "zorin"),
    ("zorin os", "zorin"),
    ("linux", "generic"),
    ("unknown", "generic"),
];

/// Lowercases and collapses separators so `Ubuntu_MATE`, `ubuntu-mate` and
/// `ubuntu mate` all compare equal.
pub fn normalize(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut last_dash = false;
    for ch in input.trim().to_lowercase().chars() {
        if ch == '-' || ch == '_' || ch.is_whitespace() {
            if !last_dash && !out.is_empty() {
                out.push('-');
                last_dash = true;
            }
        } else {
            out.push(ch);
            last_dash = false;
        }
    }
    while out.ends_with('-') {
        out.pop();
    }
    out
}

/// Looks up a table entry by canonical id (case/separator insensitive).
pub fn by_id(id: &str) -> Option<&'static Distro> {
    let key = normalize(id);
    DISTROS.iter().find(|distro| distro.id == key)
}

/// Resolves user input — an id, an alias, or a display name — to a table entry.
/// The `_small` / `-small` art suffix is ignored while matching.
pub fn canonical(input: &str) -> Option<&'static Distro> {
    let trimmed = input.trim();
    let lowered = trimmed.to_lowercase();
    let key = match lowered
        .strip_suffix("_small")
        .or_else(|| lowered.strip_suffix("-small"))
    {
        Some(stripped) => &trimmed[..stripped.len()],
        None => trimmed,
    };
    let key = normalize(key);
    if let Some(distro) = by_id(&key) {
        return Some(distro);
    }
    if let Some((_, id)) = ALIASES.iter().find(|(alias, _)| normalize(alias) == key) {
        return by_id(id);
    }
    if let Some(distro) = DISTROS.iter().find(|distro| normalize(distro.name) == key) {
        return Some(distro);
    }
    None
}

/// Like [`canonical`], but keeps strings the table does not know so callers can
/// still hand them to the ASCII lookup (which has extra droid/BSD art).
pub fn normalize_key(input: &str) -> String {
    match canonical(input) {
        Some(distro) => distro.id.to_string(),
        None => normalize(input),
    }
}

/// Maps a detected `ID`/`ID_LIKE`/`NAME` triple to the closest table entry.
///
/// Order: exact `ID`, then each `ID_LIKE` entry in the order os-release lists
/// them (so `ID_LIKE="arch"` on an unknown fork still lands on Arch), then the
/// display name, and finally the generic Tux entry.
pub fn resolve(id: &str, id_like: &[String], name: &str) -> &'static Distro {
    resolve_opt(id, id_like, name).unwrap_or_else(generic)
}

/// [`resolve`], but reports whether the distro was actually identified.
pub fn resolve_opt(id: &str, id_like: &[String], name: &str) -> Option<&'static Distro> {
    if let Some(distro) = canonical(id) {
        return Some(distro);
    }
    for like in id_like {
        if let Some(distro) = canonical(like) {
            return Some(distro);
        }
    }
    // Longest name match wins so "Ubuntu Studio" is not swallowed by "Ubuntu".
    let haystack = normalize(name);
    DISTROS
        .iter()
        .filter(|distro| distro.id != "generic")
        .filter(|distro| {
            let needle = normalize(distro.name);
            !needle.is_empty() && haystack.contains(&needle)
        })
        .max_by_key(|distro| distro.name.len())
}

/// `self`, then each upstream parent up to the family root.
pub fn chain(distro: &'static Distro) -> Vec<&'static str> {
    let mut out = vec![distro.id];
    let mut current = distro;
    while let Some(parent) = current.parent {
        out.push(parent);
        match by_id(parent) {
            Some(next) => current = next,
            None => break,
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::modules::ascii;

    #[test]
    fn resolves_every_covered_distro() {
        let covered = [
            "arch",
            "debian",
            "ubuntu",
            "kubuntu",
            "lubuntu",
            "xubuntu",
            "ubuntu-mate",
            "ubuntu-budgie",
            "ubuntu-studio",
            "edubuntu",
            "fedora",
            "rhel",
            "centos",
            "almalinux",
            "rocky",
            "oracle",
            "amzn",
            "opensuse",
            "opensuse-leap",
            "opensuse-tumbleweed",
            "sles",
            "alpine",
            "nixos",
            "gentoo",
            "void",
            "slackware",
            "linuxmint",
            "pop",
            "elementary",
            "zorin",
            "kali",
            "parrot",
            "raspbian",
            "manjaro",
            "endeavouros",
            "garuda",
            "cachyos",
            "artix",
            "clear-linux",
            "solus",
            "mx",
            "deepin",
            "kde-neon",
            "nobara",
            "steamos",
            "bazzite",
            "asahi",
            "guix",
            "android",
            "termux",
        ];
        for id in covered {
            let distro = by_id(id).unwrap_or_else(|| panic!("{id} missing from DISTROS"));
            assert_eq!(distro.id, id);
            assert!(
                ascii::has_builtin_logo(id),
                "{id} has no bundled logo of its own"
            );
        }
    }

    #[test]
    fn fallback_chains_land_on_the_right_ancestor() {
        let cases: &[(&str, &[&str])] = &[
            ("linuxmint", &["linuxmint", "ubuntu", "debian"]),
            ("endeavouros", &["endeavouros", "arch"]),
            ("garuda", &["garuda", "arch"]),
            ("cachyos", &["cachyos", "arch"]),
            ("nobara", &["nobara", "fedora"]),
            ("rocky", &["rocky", "rhel"]),
            ("almalinux", &["almalinux", "rhel"]),
            ("opensuse-tumbleweed", &["opensuse-tumbleweed", "opensuse"]),
            ("sles", &["sles", "opensuse"]),
            ("termux", &["termux", "android"]),
        ];
        for (id, expected) in cases {
            let distro = by_id(id).expect(id);
            assert_eq!(chain(distro), *expected, "chain for {id}");
        }
    }

    #[test]
    fn id_like_resolves_unknown_forks_to_their_family() {
        let cases: &[(&str, &[&str], &str)] = &[
            ("posixos", &["linuxmint"], "linuxmint"),
            ("archcraft", &["arch"], "arch"),
            ("ultramarine", &["fedora"], "fedora"),
            ("springdale", &["rhel", "centos"], "rhel"),
            ("opensuse-microos", &["opensuse", "suse"], "opensuse"),
        ];
        for (id, likes, expected) in cases {
            let likes: Vec<String> = likes.iter().map(|s| s.to_string()).collect();
            let distro = resolve(id, &likes, "");
            assert_eq!(distro.id, *expected, "ID_LIKE chain for {id}");
        }
    }

    #[test]
    fn unknown_distro_falls_back_to_generic() {
        let distro = resolve("notadistro", &[], "Not A Distro 1.0");
        assert_eq!(distro.id, "generic");
        assert_eq!(distro.name, "Linux");
        assert!(!ascii::has_builtin_logo("generic"), "generic uses Tux");
        assert!(ascii::get_builtin_ascii_art("generic").contains("#####"));
    }

    #[test]
    fn name_matching_prefers_the_longest_entry() {
        let distro = resolve("", &[], "Ubuntu Studio 24.04 LTS");
        assert_eq!(distro.id, "ubuntu-studio");
        let distro = resolve("", &[], "Pop!_OS 22.04 LTS");
        assert_eq!(distro.id, "pop");
    }

    #[test]
    fn aliases_resolve_for_ascii_distro() {
        let cases = [
            ("Arch Linux", "arch"),
            ("arch_small", "arch"),
            ("LINUX MINT", "linuxmint"),
            ("mint", "linuxmint"),
            ("Pop!_OS", "pop"),
            ("pop-os", "pop"),
            ("opensuse_tumbleweed", "opensuse-tumbleweed"),
            ("Tumbleweed", "opensuse-tumbleweed"),
            ("RHEL", "rhel"),
            ("Red Hat Enterprise Linux", "rhel"),
            ("OL", "oracle"),
            ("amazon-linux", "amzn"),
            ("raspberry pi os", "raspbian"),
            ("suse linux enterprise", "sles"),
            ("KDE neon", "kde-neon"),
            ("ubuntu_mate", "ubuntu-mate"),
            ("cachy os", "cachyos"),
        ];
        for (input, expected) in cases {
            let distro = canonical(input).unwrap_or_else(|| panic!("{input} not recognised"));
            assert_eq!(distro.id, expected, "alias {input}");
        }
    }

    #[test]
    fn every_table_entry_has_a_logo_with_sane_geometry() {
        for distro in DISTROS {
            let art = ascii::get_builtin_ascii_art(distro.id);
            assert!(
                !art.trim().is_empty(),
                "{} renders an empty logo",
                distro.id
            );
            if distro.id != "generic" {
                assert!(
                    ascii::has_builtin_logo(distro.id),
                    "{} falls back to the generic Tux logo",
                    distro.id
                );
            }
            let width = art
                .lines()
                .map(|line| {
                    let mut clean = String::new();
                    let mut chars = line.chars();
                    while let Some(ch) = chars.next() {
                        if ch == '$' && chars.next() == Some('{') {
                            for inner in chars.by_ref() {
                                if inner == '}' {
                                    break;
                                }
                            }
                        } else {
                            clean.push(ch);
                        }
                    }
                    unicode_width::UnicodeWidthStr::width(clean.as_str())
                })
                .max()
                .unwrap_or(0);
            assert!(
                width <= 56,
                "{} logo is {width} columns wide (max 56)",
                distro.id
            );
            assert!(
                !art.contains('\t'),
                "{} logo contains a tab, which breaks column alignment",
                distro.id
            );
        }
    }

    #[test]
    fn small_variants_fall_back_to_full_art() {
        for id in ["cachyos", "nobara", "bazzite", "solus", "steamos", "asahi"] {
            assert_eq!(
                ascii::get_builtin_ascii_art(&format!("{id}_small")),
                ascii::get_builtin_ascii_art(id),
                "{id} has no small variant, so it should reuse the full logo"
            );
        }
    }

    #[test]
    fn small_variants_survive_alias_normalisation() {
        assert!(ascii::has_builtin_logo("arch_small"));
        assert_eq!(
            ascii::get_builtin_ascii_art("gentoo_small"),
            ascii::get_builtin_ascii_art("Gentoo_small")
        );
        assert_eq!(normalize_key("Arch_small"), "arch");
        assert_eq!(normalize_key("Void Linux"), "void");
        assert_eq!(normalize_key("some-unlisted-droid"), "some-unlisted-droid");
    }

    #[test]
    fn chain_ends_at_the_family_root() {
        let mint = by_id("linuxmint").unwrap();
        let chain = chain(mint);
        assert_eq!(chain.first(), Some(&"linuxmint"));
        assert_eq!(chain.last(), Some(&"debian"));
        assert!(!chain.contains(&"arch"));
    }
}
