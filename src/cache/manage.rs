//! Inspection and maintenance for the on-disk collector cache.
//!
//! `infors cache stats|clear|prune` and the size cap all work from a single
//! scan of the cache directory. The scan looks only at regular `*.json` files
//! directly inside the resolved cache directory, never follows a symlink, and
//! treats a directory that is missing or vanishing mid-scan as empty: every
//! entry is an optimization, so its absence is never an error and never fails
//! a run.

use super::{CACHEABLE, SCHEMA_VERSION, default_ttl_seconds};
use serde::Deserialize;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

/// Counter file recording how many live entries the size cap has evicted.
pub(crate) const EVICTIONS_FILE: &str = ".evictions";

/// The state a cache file was found in.
///
/// The ordering is by severity so a collector group can take the maximum state
/// of its files. `Live` is the only state the read path serves; every other
/// variant is reclaimable.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum EntryState {
    /// Unreadable, truncated, or tagged with a different collector.
    Corrupt,
    /// Written by an older (or newer) schema version.
    StaleSchema,
    /// Past its TTL, or its collector is configured with a TTL of 0.
    Expired,
    /// Belongs to a collector that is never cached (dynamic data, or foreign).
    Unknown,
    /// Would be served right now.
    Live,
}

impl EntryState {
    pub fn label(self) -> &'static str {
        match self {
            Self::Corrupt => "corrupt",
            Self::StaleSchema => "stale-schema",
            Self::Expired => "expired",
            Self::Unknown => "unknown",
            Self::Live => "live",
        }
    }

    /// True when the entry can never be served and may be deleted.
    pub fn is_reclaimable(self) -> bool {
        self != Self::Live
    }
}

/// One cache file as found on disk.
#[derive(Debug, Clone)]
pub struct EntryInfo {
    pub path: PathBuf,
    pub collector: String,
    pub bytes: u64,
    /// Absent when the file could not be parsed.
    pub created_unix: Option<u64>,
    /// Configured TTL, absent for a collector that is never cached.
    pub ttl: Option<u64>,
    pub state: EntryState,
}

impl EntryInfo {
    pub fn age(&self, now: u64) -> Option<u64> {
        self.created_unix.map(|created| now.saturating_sub(created))
    }
}

/// A collector as shown by `infors cache stats`.
#[derive(Debug, Clone)]
pub struct CollectorRow {
    pub collector: String,
    pub entries: usize,
    pub bytes: u64,
    pub oldest_age: Option<u64>,
    pub newest_age: Option<u64>,
    pub ttl: Option<u64>,
    /// The most severe state among this collector's files; `None` when empty.
    pub state: Option<EntryState>,
}

/// Everything one scan of the cache directory found.
#[derive(Debug, Clone)]
pub struct Stats {
    pub dir: PathBuf,
    pub exists: bool,
    pub rows: Vec<CollectorRow>,
    pub entries: Vec<EntryInfo>,
    pub total_entries: usize,
    pub total_bytes: u64,
    pub reclaimable_entries: usize,
    pub reclaimable_bytes: u64,
}

/// Scans `dir` without changing anything on disk.
pub fn scan(dir: &Path, ttl_seconds: &HashMap<String, u64>, now: u64) -> Stats {
    let exists = dir.is_dir();
    let mut entries = Vec::new();
    if exists && let Ok(read) = fs::read_dir(dir) {
        for item in read.flatten() {
            if let Some(entry) = inspect(&item.path(), ttl_seconds, now) {
                entries.push(entry);
            }
        }
    }
    summarize(dir, exists, entries, ttl_seconds, now)
}

/// Classifies one path, or returns `None` when it is not a cache file (a
/// subdirectory, a leftover temp file, a symlink, or a file that vanished).
fn inspect(path: &Path, ttl_seconds: &HashMap<String, u64>, now: u64) -> Option<EntryInfo> {
    let name = path.file_name()?.to_str()?;
    let collector = name.strip_suffix(".json")?;
    if collector.is_empty() {
        return None;
    }

    let metadata = fs::symlink_metadata(path).ok()?;
    if !metadata.is_file() {
        return None;
    }
    let raw = fs::read(path).ok()?;

    let ttl = ttl_seconds
        .get(collector)
        .copied()
        .or_else(|| default_ttl_seconds(collector));

    let (state, created_unix) = match serde_json::from_slice::<EntryHeader>(&raw) {
        Ok(header) if header.schema != SCHEMA_VERSION => {
            (EntryState::StaleSchema, Some(header.created_unix))
        }
        Ok(header) if header.collector != collector => {
            (EntryState::Corrupt, Some(header.created_unix))
        }
        Ok(header) => {
            let state = match ttl {
                None => EntryState::Unknown,
                Some(0) => EntryState::Expired,
                Some(ttl) if now.saturating_sub(header.created_unix) > ttl => EntryState::Expired,
                Some(_) => EntryState::Live,
            };
            (state, Some(header.created_unix))
        }
        Err(_) => (EntryState::Corrupt, None),
    };

    Some(EntryInfo {
        path: path.to_path_buf(),
        collector: collector.to_string(),
        bytes: metadata.len(),
        created_unix,
        ttl,
        state,
    })
}

fn summarize(
    dir: &Path,
    exists: bool,
    entries: Vec<EntryInfo>,
    ttl_seconds: &HashMap<String, u64>,
    now: u64,
) -> Stats {
    let mut rows: BTreeMap<String, CollectorRow> = CACHEABLE
        .iter()
        .map(|(name, ttl)| {
            let configured = ttl_seconds.get(*name).copied().unwrap_or(*ttl);
            (
                (*name).to_string(),
                CollectorRow {
                    collector: (*name).to_string(),
                    entries: 0,
                    bytes: 0,
                    oldest_age: None,
                    newest_age: None,
                    ttl: Some(configured),
                    state: None,
                },
            )
        })
        .collect();

    let mut total_bytes = 0u64;
    let mut reclaimable_entries = 0usize;
    let mut reclaimable_bytes = 0u64;

    for entry in &entries {
        total_bytes = total_bytes.saturating_add(entry.bytes);
        if entry.state.is_reclaimable() {
            reclaimable_entries += 1;
            reclaimable_bytes = reclaimable_bytes.saturating_add(entry.bytes);
        }

        let row = rows
            .entry(entry.collector.clone())
            .or_insert_with(|| CollectorRow {
                collector: entry.collector.clone(),
                entries: 0,
                bytes: 0,
                oldest_age: None,
                newest_age: None,
                ttl: entry.ttl,
                state: None,
            });
        row.entries += 1;
        row.bytes = row.bytes.saturating_add(entry.bytes);
        row.state = Some(
            row.state
                .map_or(entry.state, |current| current.max(entry.state)),
        );

        if let Some(age) = entry.age(now) {
            row.oldest_age = Some(row.oldest_age.map_or(age, |current| current.max(age)));
            row.newest_age = Some(row.newest_age.map_or(age, |current| current.min(age)));
        }
    }

    Stats {
        dir: dir.to_path_buf(),
        exists,
        rows: rows.into_values().collect(),
        total_entries: entries.len(),
        total_bytes,
        reclaimable_entries,
        reclaimable_bytes,
        entries,
    }
}

/// Renders `infors cache stats`. The layout is fixed, so `grep`/`awk` on a
/// column keeps working across releases; no color is ever emitted.
pub fn render_stats(stats: &Stats, enabled: bool, max_bytes: u64, evictions: u64) -> String {
    let dir = stats.dir.display();
    let mut lines = Vec::new();

    if stats.exists {
        lines.push(format!("cache dir: {dir}"));
    } else {
        lines.push(format!("cache dir: {dir} (missing)"));
    }
    lines.push(format!("enabled: {enabled}"));
    lines.push(format!("limit: {max_bytes}B"));
    lines.push(format!("evictions: {evictions}"));
    lines.push(String::new());
    lines.push(format!(
        "{:<16} {:>7} {:>9} {:>8} {:>8} {:>8} {}",
        "collector", "entries", "bytes", "oldest", "newest", "ttl", "state"
    ));

    for row in &stats.rows {
        let bytes = format!("{}B", row.bytes);
        let oldest = row
            .oldest_age
            .map(human_age)
            .unwrap_or_else(|| "-".to_string());
        let newest = row
            .newest_age
            .map(human_age)
            .unwrap_or_else(|| "-".to_string());
        let ttl = row
            .ttl
            .map(|ttl| format!("{ttl}s"))
            .unwrap_or_else(|| "-".to_string());
        let state = row.state.map(EntryState::label).unwrap_or("-");
        lines.push(format!(
            "{:<16} {:>7} {:>9} {:>8} {:>8} {:>8} {}",
            row.collector, row.entries, bytes, oldest, newest, ttl, state
        ));
    }

    lines.push(total_line(
        stats.total_entries,
        stats.total_bytes,
        stats.reclaimable_entries,
        stats.reclaimable_bytes,
    ));

    lines.join("\n") + "\n"
}

fn total_line(entries: usize, bytes: u64, reclaimable: usize, reclaimable_bytes: u64) -> String {
    let mut line = format!("total: {}, {}B", plural(entries, "entry", "entries"), bytes);
    if reclaimable == 0 {
        line.push_str(" (0 reclaimable)");
    } else {
        line.push_str(&format!(
            " ({}, {}B)",
            plural(reclaimable, "reclaimable entry", "reclaimable entries"),
            reclaimable_bytes
        ));
    }
    line
}

pub(crate) fn plural(count: usize, singular: &str, plural: &str) -> String {
    if count == 1 {
        format!("{count} {singular}")
    } else {
        format!("{count} {plural}")
    }
}

/// A compact age such as `45s`, `12m`, `2h 5m` or `3d 4h`.
pub fn human_age(seconds: u64) -> String {
    if seconds < 60 {
        format!("{seconds}s")
    } else if seconds < 3_600 {
        format!("{}m", seconds / 60)
    } else if seconds < 86_400 {
        let hours = seconds / 3_600;
        let minutes = (seconds % 3_600) / 60;
        if minutes == 0 {
            format!("{hours}h")
        } else {
            format!("{hours}h {minutes}m")
        }
    } else {
        let days = seconds / 86_400;
        let hours = (seconds % 86_400) / 3_600;
        if hours == 0 {
            format!("{days}d")
        } else {
            format!("{days}d {hours}h")
        }
    }
}

/// What one `infors cache clear` removed.
#[derive(Debug, Clone, Default)]
pub struct ClearReport {
    pub dir_missing: bool,
    pub removed: usize,
    pub removed_bytes: u64,
    pub collectors: Vec<String>,
    pub failed: usize,
}

/// Deletes the entries of `targets`, or every entry when `targets` is `None`.
///
/// Only files found by [`scan`] are ever touched, so nothing outside the cache
/// directory can be deleted, and a file that a concurrent `infors` run removes
/// first is counted as removed rather than as a failure.
pub fn clear(
    dir: &Path,
    targets: Option<&[String]>,
    ttl_seconds: &HashMap<String, u64>,
    now: u64,
) -> ClearReport {
    let stats = scan(dir, ttl_seconds, now);
    let mut report = ClearReport {
        dir_missing: !stats.exists,
        ..ClearReport::default()
    };
    let mut collectors = BTreeSet::new();

    for entry in &stats.entries {
        let selected = match targets {
            None => true,
            Some(names) => names.iter().any(|name| name == &entry.collector),
        };
        if !selected {
            continue;
        }

        match remove(&entry.path) {
            Removal::Failed => {
                report.failed += 1;
                continue;
            }
            Removal::Removed | Removal::Gone => {}
        }

        report.removed += 1;
        report.removed_bytes = report.removed_bytes.saturating_add(entry.bytes);
        collectors.insert(entry.collector.clone());
    }

    report.collectors = collectors.into_iter().collect();
    report
}

/// What one `infors cache prune` reclaimed.
#[derive(Debug, Clone, Default)]
pub struct PruneReport {
    pub dir_missing: bool,
    pub removed: usize,
    pub removed_bytes: u64,
    pub kept: usize,
    pub kept_bytes: u64,
    pub failed: usize,
    pub removed_by_state: Vec<(EntryState, usize)>,
}

/// Deletes every entry that can never be served again: expired, corrupt,
/// older-schema, or belonging to a collector that is never cached.
///
/// Safe to run while another `infors` writes the same directory: a file that
/// disappears first counts as reclaimed, and one that cannot be removed is
/// reported rather than failing the command.
pub fn prune(dir: &Path, ttl_seconds: &HashMap<String, u64>, now: u64) -> PruneReport {
    let stats = scan(dir, ttl_seconds, now);
    let mut report = PruneReport {
        dir_missing: !stats.exists,
        ..PruneReport::default()
    };
    let mut by_state: BTreeMap<EntryState, usize> = BTreeMap::new();

    for entry in &stats.entries {
        if !entry.state.is_reclaimable() {
            report.kept += 1;
            report.kept_bytes = report.kept_bytes.saturating_add(entry.bytes);
            continue;
        }

        match remove(&entry.path) {
            Removal::Failed => {
                report.failed += 1;
                report.kept += 1;
                report.kept_bytes = report.kept_bytes.saturating_add(entry.bytes);
                continue;
            }
            Removal::Removed | Removal::Gone => {}
        }

        report.removed += 1;
        report.removed_bytes = report.removed_bytes.saturating_add(entry.bytes);
        *by_state.entry(entry.state).or_default() += 1;
    }

    report.removed_by_state = by_state.into_iter().collect();
    report
}

/// `(removed by state, bytes reclaimed, entries kept, bytes kept, failures)`.
pub fn prune_summary(report: &PruneReport) -> String {
    let detail = if report.removed_by_state.is_empty() {
        String::new()
    } else {
        let parts: Vec<String> = report
            .removed_by_state
            .iter()
            .map(|(state, count)| format!("{count} {}", state.label()))
            .collect();
        format!(" ({})", parts.join(", "))
    };

    format!(
        "pruned: {}, {}B reclaimed{detail}\nkept: {}, {}B",
        plural(report.removed, "entry", "entries"),
        report.removed_bytes,
        plural(report.kept, "entry", "entries"),
        report.kept_bytes
    )
}

enum Removal {
    Removed,
    /// Already gone: a concurrent run got there first.
    Gone,
    Failed,
}

fn remove(path: &Path) -> Removal {
    match fs::remove_file(path) {
        Ok(()) => Removal::Removed,
        Err(err) if err.kind() == io::ErrorKind::NotFound => Removal::Gone,
        Err(_) => Removal::Failed,
    }
}

/// How many live entries the size cap has evicted so far.
pub fn read_evictions(dir: &Path) -> u64 {
    fs::read_to_string(dir.join(EVICTIONS_FILE))
        .ok()
        .and_then(|text| text.trim().parse().ok())
        .unwrap_or(0)
}

/// Adds to the eviction counter. Best effort: a cache directory that cannot
/// hold the counter simply reports fewer evictions.
pub(crate) fn bump_evictions(dir: &Path, added: u64) {
    let total = read_evictions(dir).saturating_add(added);
    let _ = fs::write(dir.join(EVICTIONS_FILE), format!("{total}\n"));
}

/// One cache file: the fields the management commands read.
#[derive(Deserialize)]
struct EntryHeader {
    schema: u32,
    collector: String,
    created_unix: u64,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cache::{Cache, CacheConfig, default_ttl_map};
    use crate::config::settings::DEFAULT_MAX_BYTES;
    use crate::test_utils::TempDir;

    fn entry_json(collector: &str, schema: u32, created: u64, payload: &str) -> String {
        format!(
            r#"{{"schema":{schema},"collector":"{collector}","variant":"","created_unix":{created},"payload":"{payload}"}}"#
        )
    }

    /// A `cache/` directory inside a fresh temp dir.
    fn cache_dir(dir: &TempDir) -> PathBuf {
        let marker = dir.write("cache/.keep", "");
        marker.parent().expect("cache dir").to_path_buf()
    }

    fn write(root: &Path, name: &str, contents: &str) -> PathBuf {
        let path = root.join(name);
        fs::write(&path, contents).expect("write fixture");
        path
    }

    #[test]
    fn a_missing_directory_scans_as_empty() {
        let dir = TempDir::new("cache-scan-missing");
        let root = cache_dir(&dir).join("does-not-exist");

        let stats = scan(&root, &default_ttl_map(), 100);
        assert!(!stats.exists);
        assert_eq!(stats.total_entries, 0);
        assert_eq!(stats.total_bytes, 0);
        assert_eq!(stats.reclaimable_entries, 0);
        assert_eq!(stats.rows.len(), 4, "every configured collector is listed");
        assert!(stats.rows.iter().all(|row| row.state.is_none()));
    }

    #[test]
    fn a_partial_cache_is_grouped_per_collector() {
        let dir = TempDir::new("cache-scan-partial");
        let root = cache_dir(&dir);
        let now = 1_000_000;
        let packages = write(
            &root,
            "packages.json",
            &entry_json("packages", 1, now - 100, "1"),
        );
        let wm = write(&root, "wm.json", &entry_json("wm", 1, now - 7_200, "sway"));

        let stats = scan(&root, &default_ttl_map(), now);
        assert!(stats.exists);
        assert_eq!(stats.total_entries, 2);
        assert_eq!(
            stats.total_bytes,
            fs::metadata(&packages).unwrap().len() + fs::metadata(&wm).unwrap().len()
        );

        let rows: BTreeMap<&str, &CollectorRow> = stats
            .rows
            .iter()
            .map(|row| (row.collector.as_str(), row))
            .collect();

        let package_row = rows["packages"];
        assert_eq!(package_row.entries, 1);
        assert_eq!(package_row.state, Some(EntryState::Live));
        assert_eq!(package_row.oldest_age, Some(100));
        assert_eq!(package_row.newest_age, Some(100));
        assert_eq!(package_row.ttl, Some(86_400));

        assert_eq!(rows["wm"].state, Some(EntryState::Expired), "7200 > 3600");

        let theme_row = rows["theme"];
        assert_eq!(theme_row.entries, 0);
        assert_eq!(theme_row.bytes, 0);
        assert!(theme_row.state.is_none());
        assert_eq!(theme_row.ttl, Some(3_600));

        assert_eq!(stats.reclaimable_entries, 1);
        assert_eq!(stats.reclaimable_bytes, fs::metadata(&wm).unwrap().len());
    }

    #[test]
    fn corrupt_truncated_and_stale_entries_are_reclaimable() {
        let dir = TempDir::new("cache-scan-broken");
        let root = cache_dir(&dir);
        let now = 5_000_000;

        write(&root, "theme.json", "{ this is not json");
        let full = entry_json("wm", 1, now, "sway");
        write(&root, "wm.json", &full[..full.len() / 2]);
        write(&root, "wsl.json", &entry_json("wsl", 1, now, "22631"));
        let stale = write(&root, "packages.json", &entry_json("packages", 0, now, "1"));
        let foreign = write(&root, "uptime.json", &entry_json("uptime", 1, now, "5m"));
        // Ignored: not cache entries at all.
        write(&root, "notes.txt", "hello");
        write(&root, ".packages.1.0.tmp", "partial write");
        fs::create_dir_all(root.join("nested")).unwrap();

        let stats = scan(&root, &default_ttl_map(), now);
        let rows: BTreeMap<&str, &CollectorRow> = stats
            .rows
            .iter()
            .map(|row| (row.collector.as_str(), row))
            .collect();

        assert_eq!(
            stats.total_entries, 5,
            "temp files, notes and subdirs ignored"
        );
        assert_eq!(rows["theme"].state, Some(EntryState::Corrupt));
        assert_eq!(rows["wm"].state, Some(EntryState::Corrupt), "truncated");
        assert_eq!(rows["wsl"].state, Some(EntryState::Live));
        assert_eq!(rows["packages"].state, Some(EntryState::StaleSchema));

        // A file for a collector that is never cached is reclaimable too.
        assert_eq!(rows["uptime"].state, Some(EntryState::Unknown));
        assert_eq!(rows["uptime"].ttl, None);

        assert_eq!(stats.reclaimable_entries, 4);
        assert_eq!(
            stats.reclaimable_bytes,
            [stale, foreign]
                .iter()
                .map(|path| fs::metadata(path).unwrap().len())
                .sum::<u64>()
                + fs::metadata(root.join("theme.json")).unwrap().len()
                + fs::metadata(root.join("wm.json")).unwrap().len()
        );
    }

    #[test]
    fn stats_renders_a_stable_table_and_total() {
        let dir = TempDir::new("cache-render");
        let root = cache_dir(&dir);
        let now = 1_000_000;
        let packages = write(
            &root,
            "packages.json",
            &entry_json("packages", 1, now - 60, "1"),
        );
        write(&root, "wm.json", &entry_json("wm", 1, now - 7_200, "sway"));

        let stats = scan(&root, &default_ttl_map(), now);
        let rendered = render_stats(&stats, true, DEFAULT_MAX_BYTES, 2);
        let lines: Vec<&str> = rendered.lines().collect();

        assert_eq!(lines[0], format!("cache dir: {}", root.display()));
        assert_eq!(lines[1], "enabled: true");
        assert_eq!(lines[2], "limit: 1048576B");
        assert_eq!(lines[3], "evictions: 2");
        assert_eq!(lines[4], "");
        assert_eq!(
            lines[5],
            "collector        entries     bytes   oldest   newest      ttl state"
        );

        let row = |name: &str| {
            lines
                .iter()
                .find(|line| line.starts_with(name) && !line.starts_with("total"))
                .map(|line| {
                    line.split_whitespace()
                        .map(str::to_string)
                        .collect::<Vec<_>>()
                })
                .expect("collector row")
        };

        let packages_bytes = format!("{}B", fs::metadata(&packages).unwrap().len());
        assert_eq!(
            row("packages"),
            [
                "packages",
                "1",
                packages_bytes.as_str(),
                "1m",
                "1m",
                "86400s",
                "live"
            ]
        );
        assert_eq!(row("theme"), ["theme", "0", "0B", "-", "-", "3600s", "-"]);
        assert_eq!(row("wm")[6], "expired");

        let wm_bytes = fs::metadata(root.join("wm.json")).unwrap().len();
        let all_bytes = fs::metadata(&packages).unwrap().len() + wm_bytes;
        assert_eq!(
            lines.last().expect("total line"),
            &format!("total: 2 entries, {all_bytes}B (1 reclaimable entry, {wm_bytes}B)")
        );
        assert!(
            !rendered.contains('\u{1b}'),
            "no ANSI escapes in cache output"
        );
    }

    #[test]
    fn clear_selects_one_collector_or_everything() {
        let dir = TempDir::new("cache-clear");
        let root = cache_dir(&dir);
        let now = 1_000;
        write(&root, "packages.json", &entry_json("packages", 1, now, "1"));
        write(&root, "theme.json", &entry_json("theme", 1, now, "Adwaita"));
        let other = write(&root, "notes.txt", "keep me");

        let selective = clear(&root, Some(&["theme".to_string()]), &default_ttl_map(), now);
        assert_eq!(selective.removed, 1);
        assert_eq!(selective.collectors, vec!["theme".to_string()]);
        assert!(!root.join("theme.json").exists());
        assert!(root.join("packages.json").exists());

        let everything = clear(&root, None, &default_ttl_map(), now);
        assert_eq!(everything.removed, 1);
        assert!(!root.join("packages.json").exists());
        assert!(
            other.exists(),
            "files that are not entries are never deleted"
        );
        assert_eq!(everything.failed, 0);
    }

    #[test]
    fn clearing_a_missing_directory_is_success() {
        let dir = TempDir::new("cache-clear-missing");
        let root = cache_dir(&dir).join("gone");
        let report = clear(&root, None, &default_ttl_map(), 10);
        assert!(report.dir_missing);
        assert_eq!(report.removed, 0);
        assert_eq!(report.failed, 0);
    }

    #[test]
    fn prune_reclaims_everything_that_can_never_be_served() {
        let dir = TempDir::new("cache-prune");
        let root = cache_dir(&dir);
        let now = 1_000_000;
        let live = write(
            &root,
            "packages.json",
            &entry_json("packages", 1, now - 10, "1"),
        );
        write(&root, "wm.json", &entry_json("wm", 1, now - 7_200, "sway"));
        write(&root, "theme.json", "{ truncated");
        write(&root, "wsl.json", &entry_json("wsl", 0, now, "22631"));
        write(&root, "uptime.json", &entry_json("uptime", 1, now, "5m"));

        let report = prune(&root, &default_ttl_map(), now);
        assert_eq!(report.removed, 4);
        assert_eq!(report.kept, 1);
        assert_eq!(report.failed, 0);
        assert!(report.removed_bytes > 0);
        assert_eq!(
            report.removed_by_state,
            vec![
                (EntryState::Corrupt, 1),
                (EntryState::StaleSchema, 1),
                (EntryState::Expired, 1),
                (EntryState::Unknown, 1),
            ]
        );
        assert!(live.exists(), "a live entry is kept");
        assert_eq!(
            fs::read_dir(&root).unwrap().count(),
            2,
            "only packages.json and the marker remain"
        );
    }

    #[test]
    fn pruning_a_clean_cache_reclaims_nothing() {
        let dir = TempDir::new("cache-prune-clean");
        let root = cache_dir(&dir);
        let now = 1_000_000;
        write(&root, "packages.json", &entry_json("packages", 1, now, "1"));

        let report = prune(&root, &default_ttl_map(), now);
        assert_eq!(report.removed, 0);
        assert_eq!(report.removed_bytes, 0);
        assert_eq!(report.kept, 1);
        assert!(report.removed_by_state.is_empty());
        let bytes = fs::metadata(root.join("packages.json")).unwrap().len();
        assert_eq!(
            prune_summary(&report),
            format!("pruned: 0 entries, 0B reclaimed\nkept: 1 entry, {bytes}B")
        );
    }

    /// The scan and the delete are separate steps, so an entry can be gone by
    /// the time it is removed; that is the race `infors cache prune` runs into
    /// whenever another `infors` rewrites the file.
    #[test]
    fn a_vanished_entry_is_not_a_failure() {
        let dir = TempDir::new("cache-prune-gone");
        let root = cache_dir(&dir);
        let path = write(&root, "wm.json", &entry_json("wm", 1, 0, "sway"));

        let stats = scan(&root, &default_ttl_map(), 10_000);
        assert_eq!(stats.entries.len(), 1);
        fs::remove_file(&path).unwrap();
        assert!(matches!(remove(&path), Removal::Gone));
    }

    #[test]
    fn prune_runs_alongside_a_writing_cache_without_damage() {
        let dir = TempDir::new("cache-prune-race");
        let root = cache_dir(&dir);
        let ttl = default_ttl_map();
        // Expired entries give prune something to reclaim on every pass.
        for name in ["packages", "theme", "wm", "wsl"] {
            write(
                &root,
                &format!("{name}.json"),
                &entry_json(name, 1, 0, "old"),
            );
        }

        let writer = Cache::new(CacheConfig {
            enabled: true,
            refresh: true,
            dir: Some(root.clone()),
            ttl_seconds: ttl.clone(),
            max_bytes: DEFAULT_MAX_BYTES,
        });
        let handle = std::thread::spawn(move || {
            for round in 0..40u64 {
                let _: (Option<String>, bool) =
                    writer.resolve("packages", "tiny", || Some(format!("round-{round}")));
                let _: (Option<String>, bool) =
                    writer.resolve("theme", "", || Some("Adwaita".to_string()));
            }
        });

        for _ in 0..40 {
            let report = prune(&root, &ttl, crate::cache::unix_now());
            assert!(!report.dir_missing);
        }
        handle.join().expect("writer finished");

        let stats = scan(&root, &ttl, crate::cache::unix_now());
        assert!(
            stats
                .entries
                .iter()
                .all(|entry| entry.state != EntryState::Corrupt),
            "a concurrent prune must never leave a half-written entry behind"
        );
    }

    #[test]
    fn human_age_is_compact() {
        assert_eq!(human_age(0), "0s");
        assert_eq!(human_age(59), "59s");
        assert_eq!(human_age(60), "1m");
        assert_eq!(human_age(3_599), "59m");
        assert_eq!(human_age(3_600), "1h");
        assert_eq!(human_age(7_500), "2h 5m");
        assert_eq!(human_age(86_400), "1d");
        assert_eq!(human_age(93_600), "1d 2h");
    }

    #[cfg(unix)]
    #[test]
    fn symlinked_entries_are_ignored_and_never_deleted() {
        let dir = TempDir::new("cache-symlink");
        let root = cache_dir(&dir);
        let outside = dir.write("outside.json", &entry_json("packages", 1, 0, "keep"));
        std::os::unix::fs::symlink(&outside, root.join("packages.json")).expect("symlink");

        let stats = scan(&root, &default_ttl_map(), 10);
        assert_eq!(stats.total_entries, 0, "a symlink is not a cache entry");

        let report = clear(&root, None, &default_ttl_map(), 10);
        assert_eq!(report.removed, 0);
        assert!(
            outside.exists(),
            "nothing outside the cache directory is deleted"
        );
        assert!(root.join("packages.json").exists(), "the link itself stays");
    }
}
