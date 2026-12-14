//! Optional on-disk cache for slow collectors.
//!
//! The cache stores the *final* value a collector returns, keyed by collector
//! name plus a variant string (for collectors whose output depends on a flag).
//! It is purely an optimization: a missing, stale, corrupt or unreadable entry
//! always falls back to running the collector, and a failed write is ignored.
//!
//! Only collectors listed in [`CACHEABLE`] are ever cached. Dynamic values such
//! as disk usage, memory, uptime and the now-playing song are intentionally
//! absent and are always collected live.

use serde::{Serialize, de::DeserializeOwned};
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use crate::config::settings::{CacheSection, DEFAULT_MAX_BYTES};

pub mod cli;
pub mod manage;

/// Bumped whenever the on-disk format or a cached payload type changes. Entries
/// written by another schema version are ignored and replaced on the next run.
pub const SCHEMA_VERSION: u32 = 1;

/// Collectors that cost enough to be worth caching, with their default TTLs.
///
/// Measured on a warm machine (release build): `theme` ~21 ms, `wm` ~17 ms, and
/// `packages` up to ~25 ms on hosts that shell out to `rpm`/`xbps`; every other
/// collector stays well under 10 ms, so caching them would only add I/O.
/// Everything not listed here is live data.
pub(crate) const CACHEABLE: &[(&str, u64)] = &[
    ("packages", 86_400),
    ("theme", 3_600),
    ("wm", 3_600),
    // The Windows build behind WSL only changes on a Windows update.
    ("wsl", 86_400),
];

static TEMP_COUNTER: AtomicU64 = AtomicU64::new(0);

/// Returns the built-in TTL for `collector`, or `None` when it is never cached.
pub fn default_ttl_seconds(collector: &str) -> Option<u64> {
    CACHEABLE
        .iter()
        .find(|(name, _)| *name == collector)
        .map(|(_, ttl)| *ttl)
}

/// A copy of the default TTL map, suitable for `CacheConfig`.
pub fn default_ttl_map() -> HashMap<String, u64> {
    CACHEABLE
        .iter()
        .map(|(name, ttl)| ((*name).to_string(), *ttl))
        .collect()
}

/// Runtime cache settings: the config section merged with CLI overrides.
#[derive(Debug, Clone)]
pub struct CacheConfig {
    pub enabled: bool,
    pub refresh: bool,
    pub dir: Option<PathBuf>,
    pub ttl_seconds: HashMap<String, u64>,
    /// Upper bound for the bytes held by the cache directory.
    pub max_bytes: u64,
}

impl Default for CacheConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            refresh: false,
            dir: None,
            ttl_seconds: default_ttl_map(),
            max_bytes: DEFAULT_MAX_BYTES,
        }
    }
}

impl CacheConfig {
    /// Merges the `cache` config section with the `--no-cache`, `--refresh` and
    /// `--cache-dir` flags. CLI values win over the config file.
    pub fn from_config(
        section: &CacheSection,
        no_cache: bool,
        refresh: bool,
        dir_override: Option<&str>,
    ) -> Self {
        let mut ttl_seconds = default_ttl_map();
        for (name, seconds) in &section.ttl_seconds {
            if default_ttl_seconds(name).is_some() {
                ttl_seconds.insert(name.clone(), *seconds);
            }
        }

        let dir = dir_override
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(str::to_string)
            .or_else(|| {
                section
                    .dir
                    .clone()
                    .map(|value| value.trim().to_string())
                    .filter(|value| !value.is_empty())
            })
            .map(|value| expand_path(&value));

        Self {
            enabled: section.enabled && !no_cache,
            refresh,
            dir,
            ttl_seconds,
            max_bytes: section.max_bytes,
        }
    }

    /// The directory this configuration resolves to, without creating it.
    ///
    /// Management commands (`infors cache stats|clear|prune`) inspect a
    /// directory that may not exist yet, and must never create one.
    pub fn resolve_dir(&self) -> Option<PathBuf> {
        self.dir.clone().or_else(default_cache_dir)
    }
}

/// Expands a leading `~/` so `dir` works the way users expect in a config file.
fn expand_path(value: &str) -> PathBuf {
    let value = value.trim();
    if let Some(rest) = value.strip_prefix("~/")
        && let Some(home) = dirs::home_dir()
    {
        return home.join(rest);
    }
    PathBuf::from(value)
}

/// The cache handle handed to the collectors. Cloning is cheap (a few fields).
#[derive(Clone)]
pub struct Cache {
    config: CacheConfig,
    /// Resolved lazily on first use; `None` when no writable directory exists.
    dir: once_cell::sync::OnceCell<Option<PathBuf>>,
}

impl Cache {
    pub fn new(config: CacheConfig) -> Self {
        Self {
            config,
            dir: once_cell::sync::OnceCell::new(),
        }
    }

    /// A cache that never reads or writes anything.
    pub fn disabled() -> Self {
        Self::new(CacheConfig {
            enabled: false,
            ..CacheConfig::default()
        })
    }

    /// A fingerprint of the current graphical session. Desktop values (WM,
    /// theme) are only reused inside the session that produced them, so a
    /// second login, a different `DISPLAY` or a headless run never sees another
    /// session's cached value.
    pub fn session_fingerprint() -> String {
        [
            "XDG_SESSION_ID",
            "XDG_SESSION_TYPE",
            "DISPLAY",
            "WAYLAND_DISPLAY",
            "XDG_RUNTIME_DIR",
            "DESKTOP_SESSION",
            "XDG_CURRENT_DESKTOP",
        ]
        .iter()
        .map(|key| format!("{key}={}", std::env::var(key).unwrap_or_default()))
        .collect::<Vec<_>>()
        .join(";")
    }

    /// Returns the cached value for `collector`/`variant` when it is fresh,
    /// otherwise runs `compute` and stores the result. The flag reports whether
    /// the returned value came from the cache.
    pub fn resolve<T, F>(&self, collector: &str, variant: &str, compute: F) -> (T, bool)
    where
        T: Serialize + DeserializeOwned,
        F: FnOnce() -> T,
    {
        let Some(ttl) = self.ttl_seconds(collector) else {
            return (compute(), false);
        };

        if self.config.refresh {
            let value = compute();
            if !self.store(collector, variant, &value, unix_now()) {
                // The refreshed value is unavailable: drop the old entry so the
                // next ordinary run cannot resurrect it.
                self.invalidate(collector);
            }
            return (value, false);
        }

        if let Some(value) = self.load(collector, variant, ttl) {
            return (value, true);
        }

        let value = compute();
        self.store(collector, variant, &value, unix_now());
        (value, false)
    }

    /// TTL for `collector`, or `None` when the collector must stay live.
    fn ttl_seconds(&self, collector: &str) -> Option<u64> {
        if !self.config.enabled {
            return None;
        }
        let default_ttl = default_ttl_seconds(collector)?;
        match self.config.ttl_seconds.get(collector).copied() {
            Some(0) => None,
            Some(ttl) => Some(ttl),
            None => Some(default_ttl),
        }
    }

    fn load<T: DeserializeOwned>(&self, collector: &str, variant: &str, ttl: u64) -> Option<T> {
        let path = self.dir()?.join(format!("{collector}.json"));
        let bytes = fs::read(path).ok()?;
        let entry: Entry<T> = serde_json::from_slice(&bytes).ok()?;

        if entry.schema != SCHEMA_VERSION
            || entry.collector != collector
            || entry.variant != variant
        {
            return None;
        }

        if unix_now().saturating_sub(entry.created_unix) > ttl {
            return None;
        }

        Some(entry.payload)
    }

    /// Writes an entry, returning `false` when nothing was persisted (a
    /// `null` payload, an entry larger than the size cap, or any I/O failure).
    fn store<T: Serialize>(
        &self,
        collector: &str,
        variant: &str,
        value: &T,
        created_unix: u64,
    ) -> bool {
        let Ok(payload) = serde_json::to_value(value) else {
            return false;
        };
        // `null` means "collector had nothing to report"; never persist that.
        if payload.is_null() {
            return false;
        }

        let entry = Entry {
            schema: SCHEMA_VERSION,
            collector: collector.to_string(),
            variant: variant.to_string(),
            created_unix,
            payload,
        };
        let Ok(bytes) = serde_json::to_vec(&entry) else {
            return false;
        };
        // A single entry the cap cannot hold is never written, so the cache
        // cannot thrash by evicting everything to make room for it.
        if bytes.len() as u64 > self.config.max_bytes {
            return false;
        }

        let Some(dir) = self.dir() else {
            return false;
        };

        // Unique temp name so concurrent runs never clobber each other's temp
        // file; `rename` is atomic on the same filesystem.
        let distinct = TEMP_COUNTER.fetch_add(1, Ordering::Relaxed);
        let temp = dir.join(format!(
            ".{collector}.{}.{}.tmp",
            std::process::id(),
            distinct
        ));
        if fs::write(&temp, &bytes).is_err() {
            return false;
        }
        if !self.make_room(dir, collector, bytes.len() as u64) {
            let _ = fs::remove_file(&temp);
            return false;
        }
        if fs::rename(&temp, dir.join(format!("{collector}.json"))).is_err() {
            let _ = fs::remove_file(&temp);
            return false;
        }
        true
    }

    /// Makes room for an entry of `incoming` bytes under the size cap, returning
    /// `false` when it still does not fit afterwards.
    ///
    /// Reclaimable entries (expired, corrupt, older schema, or for a collector
    /// that is no longer cached) go first, oldest first; only then are the
    /// oldest live entries evicted, and each eviction is counted for `cache
    /// stats`. Files vanish at any moment when several `infors` processes run,
    /// so a missing file frees its bytes and is not an error.
    fn make_room(&self, dir: &Path, keep: &str, incoming: u64) -> bool {
        let cap = self.config.max_bytes;
        let mut total = 0u64;
        let mut candidates: Vec<manage::EntryInfo> = Vec::new();
        for entry in manage::scan(dir, &self.config.ttl_seconds, unix_now()).entries {
            // The entry being written replaces its own file.
            if entry.collector == keep {
                continue;
            }
            total = total.saturating_add(entry.bytes);
            candidates.push(entry);
        }

        if total.saturating_add(incoming) <= cap {
            return true;
        }

        candidates.sort_by_key(|entry| {
            (
                entry.state == manage::EntryState::Live,
                entry.created_unix.unwrap_or(0),
            )
        });

        let mut evicted = 0u64;
        for entry in &candidates {
            if total.saturating_add(incoming) <= cap {
                break;
            }
            match fs::remove_file(&entry.path) {
                Ok(()) => {
                    total = total.saturating_sub(entry.bytes);
                    if entry.state == manage::EntryState::Live {
                        evicted += 1;
                    }
                }
                Err(err) if err.kind() == std::io::ErrorKind::NotFound => {
                    total = total.saturating_sub(entry.bytes);
                }
                Err(_) => {}
            }
        }

        if evicted > 0 {
            manage::bump_evictions(dir, evicted);
        }

        total.saturating_add(incoming) <= cap
    }

    /// Best-effort removal of a collector's entry. Used when an explicit
    /// refresh discovers the value is no longer available.
    fn invalidate(&self, collector: &str) {
        if let Some(dir) = self.dir() {
            let _ = fs::remove_file(dir.join(format!("{collector}.json")));
        }
    }

    fn dir(&self) -> Option<&Path> {
        self.dir
            .get_or_init(|| {
                let dir = self.config.resolve_dir()?;
                fs::create_dir_all(&dir).ok()?;
                Some(dir)
            })
            .as_deref()
    }
}

/// `$XDG_CACHE_HOME/infors` on Unix (or `~/.cache/infors`), and
/// `%LOCALAPPDATA%\infors\cache` on Windows.
fn default_cache_dir() -> Option<PathBuf> {
    #[cfg(windows)]
    {
        std::env::var_os("LOCALAPPDATA")
            .map(|base| PathBuf::from(base).join("infors").join("cache"))
    }

    #[cfg(not(windows))]
    {
        dirs::cache_dir().map(|base| base.join("infors"))
    }
}

pub fn unix_now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|elapsed| elapsed.as_secs())
        .unwrap_or(0)
}

/// One cache file: a schema tag, the collector it belongs to, the flag variant
/// it was produced with, a timestamp and the serialized payload.
#[derive(Serialize, serde::Deserialize)]
struct Entry<T> {
    schema: u32,
    collector: String,
    variant: String,
    created_unix: u64,
    payload: T,
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;

    fn unique_dir(label: &str) -> PathBuf {
        let unique = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        std::env::temp_dir().join(format!("infors_cache_{label}_{unique}"))
    }

    fn cache_in(dir: &Path) -> Cache {
        Cache::new(CacheConfig {
            enabled: true,
            refresh: false,
            dir: Some(dir.to_path_buf()),
            ttl_seconds: default_ttl_map(),
            max_bytes: DEFAULT_MAX_BYTES,
        })
    }

    fn cache_with_cap(dir: &Path, cap: u64) -> Cache {
        Cache::new(CacheConfig {
            enabled: true,
            refresh: false,
            dir: Some(dir.to_path_buf()),
            ttl_seconds: default_ttl_map(),
            max_bytes: cap,
        })
    }

    fn packages_json(dir: &Path) -> PathBuf {
        dir.join("packages.json")
    }

    #[test]
    fn cold_then_warm_round_trip() {
        let dir = unique_dir("round_trip");
        let cache = cache_in(&dir);
        let calls = Cell::new(0);

        let (first, first_cached): (Option<String>, bool) =
            cache.resolve("packages", "tiny", || {
                calls.set(calls.get() + 1);
                Some("1234 (dpkg)".to_string())
            });
        let (second, second_cached): (Option<String>, bool) =
            cache.resolve("packages", "tiny", || {
                calls.set(calls.get() + 1);
                Some("9999 (dpkg)".to_string())
            });

        assert_eq!(calls.get(), 1, "warm run must not touch the collector");
        assert!(!first_cached);
        assert!(second_cached);
        assert_eq!(first, Some("1234 (dpkg)".to_string()));
        assert_eq!(second, first);

        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn ttl_expiry_forces_recompute() {
        let dir = unique_dir("ttl");
        let cache = cache_in(&dir);
        cache.store("packages", "tiny", &Some("old".to_string()), 0);

        let calls = Cell::new(0);
        let (value, cached): (Option<String>, bool) = cache.resolve("packages", "tiny", || {
            calls.set(calls.get() + 1);
            Some("new".to_string())
        });

        assert_eq!(calls.get(), 1);
        assert!(!cached);
        assert_eq!(value, Some("new".to_string()));

        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn fresh_entry_within_ttl_is_served() {
        let dir = unique_dir("fresh");
        let cache = cache_in(&dir);
        cache.store("wm", "", &Some("sway".to_string()), unix_now());

        let calls = Cell::new(0);
        let (value, cached): (Option<String>, bool) = cache.resolve("wm", "", || {
            calls.set(calls.get() + 1);
            Some("i3".to_string())
        });

        assert_eq!(calls.get(), 0);
        assert!(cached);
        assert_eq!(value, Some("sway".to_string()));

        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn corrupt_file_is_ignored_and_rewritten() {
        let dir = unique_dir("corrupt");
        fs::create_dir_all(&dir).unwrap();
        fs::write(packages_json(&dir), b"{ this is not json").unwrap();

        let cache = cache_in(&dir);
        let (value, cached): (Option<String>, bool) =
            cache.resolve("packages", "tiny", || Some("fresh".to_string()));

        assert!(!cached);
        assert_eq!(value, Some("fresh".to_string()));

        let rewritten = fs::read_to_string(packages_json(&dir)).unwrap();
        let entry: Entry<Option<String>> = serde_json::from_str(&rewritten).unwrap();
        assert_eq!(entry.payload, Some("fresh".to_string()));

        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn truncated_file_is_ignored_and_rewritten() {
        let dir = unique_dir("truncated");
        fs::create_dir_all(&dir).unwrap();
        let full = r#"{"schema":1,"collector":"packages","variant":"tiny","created_unix":1,"payload":"abc"}"#;
        fs::write(packages_json(&dir), &full[..full.len() / 2]).unwrap();

        let cache = cache_in(&dir);
        let (value, cached): (Option<String>, bool) =
            cache.resolve("packages", "tiny", || Some("fresh".to_string()));

        assert!(!cached);
        assert_eq!(value, Some("fresh".to_string()));
        assert!(
            serde_json::from_slice::<Entry<Option<String>>>(
                &fs::read(packages_json(&dir)).unwrap()
            )
            .is_ok()
        );

        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn older_schema_is_ignored_and_rewritten() {
        let dir = unique_dir("schema");
        fs::create_dir_all(&dir).unwrap();
        fs::write(
            packages_json(&dir),
            r#"{"schema":0,"collector":"packages","variant":"tiny","created_unix":9999999999,"payload":"stale"}"#,
        )
        .unwrap();

        let cache = cache_in(&dir);
        let (value, cached): (Option<String>, bool) =
            cache.resolve("packages", "tiny", || Some("fresh".to_string()));

        assert!(!cached);
        assert_eq!(value, Some("fresh".to_string()));
        let entry: Entry<Option<String>> =
            serde_json::from_slice(&fs::read(packages_json(&dir)).unwrap()).unwrap();
        assert_eq!(entry.schema, SCHEMA_VERSION);

        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn mismatched_variant_or_collector_is_ignored() {
        let dir = unique_dir("variant");
        let cache = cache_in(&dir);
        cache.store("packages", "on", &Some("on-value".to_string()), unix_now());

        let (value, cached): (Option<String>, bool) =
            cache.resolve("packages", "tiny", || Some("tiny-value".to_string()));
        assert!(!cached);
        assert_eq!(value, Some("tiny-value".to_string()));

        // A file named after one collector but tagged as another is rejected.
        fs::write(
            dir.join("theme.json"),
            r#"{"schema":1,"collector":"wm","variant":"","created_unix":9999999999,"payload":"sway"}"#,
        )
        .unwrap();
        let (theme, cached): (Option<String>, bool) =
            cache.resolve("theme", "", || Some("Adwaita".to_string()));
        assert!(!cached);
        assert_eq!(theme, Some("Adwaita".to_string()));

        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn writes_are_atomic_and_leave_no_temp_files() {
        let dir = unique_dir("atomic");
        let cache = cache_in(&dir);
        let _: (Option<String>, bool) = cache.resolve("packages", "tiny", || Some("p".to_string()));

        let names: Vec<String> = fs::read_dir(&dir)
            .unwrap()
            .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        assert_eq!(names, vec!["packages.json".to_string()]);

        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn disabled_cache_never_reads_or_writes() {
        let dir = unique_dir("disabled");
        let cache = cache_in(&dir);
        cache.store("packages", "tiny", &Some("stale".to_string()), unix_now());

        let disabled = Cache::new(CacheConfig {
            enabled: false,
            dir: Some(dir.clone()),
            ..CacheConfig::default()
        });
        let (value, cached): (Option<String>, bool) =
            disabled.resolve("packages", "tiny", || Some("live".to_string()));
        assert!(!cached);
        assert_eq!(value, Some("live".to_string()));

        let entry: Entry<Option<String>> =
            serde_json::from_slice(&fs::read(packages_json(&dir)).unwrap()).unwrap();
        assert_eq!(entry.payload, Some("stale".to_string()));

        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn refresh_ignores_and_rewrites_the_entry() {
        let dir = unique_dir("refresh");
        let cache = cache_in(&dir);
        cache.store("packages", "tiny", &Some("stale".to_string()), unix_now());

        let refreshing = Cache::new(CacheConfig {
            enabled: true,
            refresh: true,
            dir: Some(dir.clone()),
            ttl_seconds: default_ttl_map(),
            max_bytes: DEFAULT_MAX_BYTES,
        });
        let (value, cached): (Option<String>, bool) =
            refreshing.resolve("packages", "tiny", || Some("fresh".to_string()));
        assert!(!cached);
        assert_eq!(value, Some("fresh".to_string()));

        let entry: Entry<Option<String>> =
            serde_json::from_slice(&fs::read(packages_json(&dir)).unwrap()).unwrap();
        assert_eq!(entry.payload, Some("fresh".to_string()));

        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn zero_ttl_disables_a_collector() {
        assert_eq!(default_ttl_seconds("packages"), Some(86_400));

        let dir = unique_dir("zero_ttl");
        let cache = Cache::new(CacheConfig {
            enabled: true,
            refresh: false,
            dir: Some(dir.clone()),
            ttl_seconds: HashMap::from([("packages".to_string(), 0)]),
            max_bytes: DEFAULT_MAX_BYTES,
        });
        let (value, cached): (Option<String>, bool) =
            cache.resolve("packages", "tiny", || Some("live".to_string()));
        assert!(!cached);
        assert_eq!(value, Some("live".to_string()));
        assert!(!packages_json(&dir).exists(), "nothing should be written");
    }

    #[test]
    fn dynamic_collectors_are_never_cached() {
        for name in [
            "disk", "memory", "uptime", "song", "battery", "os_age", "cpu", "gpu", "shell",
            "distro", "model", "kernel", "os",
        ] {
            assert_eq!(default_ttl_seconds(name), None, "{name} must stay live");
        }

        let dir = unique_dir("dynamic");
        fs::create_dir_all(&dir).unwrap();
        fs::write(
            dir.join("uptime.json"),
            r#"{"schema":1,"collector":"uptime","variant":"","created_unix":9999999999,"payload":"99d"}"#,
        )
        .unwrap();

        let cache = cache_in(&dir);
        let calls = Cell::new(0);
        let (value, cached): (Option<String>, bool) = cache.resolve("uptime", "", || {
            calls.set(calls.get() + 1);
            Some("5m".to_string())
        });

        assert_eq!(calls.get(), 1);
        assert!(!cached);
        assert_eq!(value, Some("5m".to_string()));
        let untouched = fs::read_to_string(dir.join("uptime.json")).unwrap();
        assert!(
            untouched.contains("99d"),
            "live-only collector must not write"
        );

        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn none_results_are_not_cached() {
        let dir = unique_dir("none");
        let cache = cache_in(&dir);
        let _: (Option<String>, bool) = cache.resolve("theme", "", || None);
        assert!(!dir.join("theme.json").exists());

        fs::remove_dir_all(dir).ok();
    }

    #[test]
    fn unwritable_cache_dir_degrades_silently() {
        let dir = unique_dir("blocked");
        let blocker = dir.join("not_a_dir");
        fs::create_dir_all(&dir).unwrap();
        fs::write(&blocker, b"x").unwrap();

        let cache = Cache::new(CacheConfig {
            enabled: true,
            refresh: false,
            dir: Some(blocker.join("cache")),
            ttl_seconds: default_ttl_map(),
            max_bytes: DEFAULT_MAX_BYTES,
        });
        let (value, cached): (Option<String>, bool) =
            cache.resolve("packages", "tiny", || Some("live".to_string()));
        assert!(!cached);
        assert_eq!(value, Some("live".to_string()));

        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn refresh_to_none_invalidates_the_old_entry() {
        let dir = unique_dir("refresh_none");
        let cache = cache_in(&dir);
        cache.store("wm", "", &Some("i3".to_string()), unix_now());
        assert!(dir.join("wm.json").exists());

        let refreshing = Cache::new(CacheConfig {
            enabled: true,
            refresh: true,
            dir: Some(dir.clone()),
            ttl_seconds: default_ttl_map(),
            max_bytes: DEFAULT_MAX_BYTES,
        });
        let (value, cached): (Option<String>, bool) = refreshing.resolve("wm", "", || None);
        assert!(!cached);
        assert_eq!(value, None);
        assert!(
            !dir.join("wm.json").exists(),
            "a refreshed absent value must drop the stale entry"
        );

        // An ordinary lookup afterwards must not resurrect the old value.
        let ordinary = cache_in(&dir);
        let (value, cached): (Option<String>, bool) =
            ordinary.resolve("wm", "", || Some("sway".to_string()));
        assert!(!cached);
        assert_eq!(value, Some("sway".to_string()));

        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn session_fingerprint_tracks_display_context() {
        let env_lock = crate::test_utils::EnvLock::acquire(&[
            "DISPLAY",
            "WAYLAND_DISPLAY",
            "XDG_SESSION_ID",
            "XDG_SESSION_TYPE",
            "XDG_RUNTIME_DIR",
            "DESKTOP_SESSION",
            "XDG_CURRENT_DESKTOP",
        ]);

        env_lock.set_var("DISPLAY", ":7");
        env_lock.remove_var("WAYLAND_DISPLAY");
        let x11 = Cache::session_fingerprint();
        assert!(x11.contains("DISPLAY=:7"), "{x11}");

        env_lock.set_var("DISPLAY", ":8");
        let other = Cache::session_fingerprint();
        assert_ne!(x11, other, "different displays must not share a variant");

        env_lock.remove_var("DISPLAY");
        env_lock.set_var("WAYLAND_DISPLAY", "wayland-0");
        let wayland = Cache::session_fingerprint();
        assert_ne!(other, wayland);

        drop(env_lock);
    }

    #[test]
    fn cli_dir_override_beats_config_section() {
        let section = CacheSection {
            enabled: true,
            ttl_seconds: HashMap::from([("packages".to_string(), 42)]),
            dir: Some("/from/config".to_string()),
            ..CacheSection::default()
        };
        let config = CacheConfig::from_config(&section, false, false, Some("/from/cli"));

        assert_eq!(config.dir, Some(PathBuf::from("/from/cli")));
        assert_eq!(config.ttl_seconds.get("packages"), Some(&42));
        assert_eq!(config.ttl_seconds.get("wm"), Some(&3_600));
    }

    #[test]
    fn no_cache_flag_wins_over_config() {
        let section = CacheSection {
            enabled: true,
            ttl_seconds: HashMap::new(),
            dir: None,
            ..CacheSection::default()
        };
        assert!(!CacheConfig::from_config(&section, true, false, None).enabled);
    }

    #[test]
    fn empty_dir_values_are_ignored() {
        let section = CacheSection {
            enabled: true,
            ttl_seconds: HashMap::new(),
            dir: Some("   ".to_string()),
            ..CacheSection::default()
        };
        assert_eq!(
            CacheConfig::from_config(&section, false, false, Some("")).dir,
            None
        );
    }

    #[test]
    fn the_size_cap_is_read_from_the_config_section() {
        assert_eq!(DEFAULT_MAX_BYTES, 1_048_576);
        assert_eq!(CacheSection::default().max_bytes, DEFAULT_MAX_BYTES);
        assert_eq!(CacheConfig::default().max_bytes, DEFAULT_MAX_BYTES);

        let section = CacheSection {
            max_bytes: 4_096,
            ..CacheSection::default()
        };
        assert_eq!(
            CacheConfig::from_config(&section, false, false, None).max_bytes,
            4_096
        );
    }

    #[test]
    fn resolve_dir_does_not_create_the_directory() {
        let dir = unique_dir("resolve");
        let config = cache_in(&dir).config;
        assert_eq!(
            config.resolve_dir(),
            Some(dir.clone()),
            "the configured directory is reported as-is"
        );
        assert!(!dir.exists(), "management must not create the directory");
    }

    /// The on-disk size of one entry, so cap assertions do not hardcode JSON.
    fn entry_size(dir: &Path, collector: &str, variant: &str, payload: &str, created: u64) -> u64 {
        let cache = cache_with_cap(dir, 1 << 20);
        cache.store(collector, variant, &Some(payload.to_string()), created);
        fs::metadata(dir.join(format!("{collector}.json")))
            .expect("entry written")
            .len()
    }

    #[test]
    fn the_size_cap_evicts_the_oldest_entry_first() {
        let now = unix_now();
        let payload = "p".repeat(60);
        let measured = unique_dir("cap_measure");
        let theme_size = entry_size(&measured, "theme", "", &payload, now - 200);
        let wm_size = entry_size(&measured, "wm", "", &payload, now - 100);
        fs::remove_dir_all(&measured).unwrap();

        let dir = unique_dir("cap_evict");
        let cache = cache_with_cap(&dir, theme_size + wm_size);
        cache.store("packages", "tiny", &Some(payload.clone()), now - 300);
        cache.store("theme", "", &Some(payload.clone()), now - 200);
        assert!(cache.store("wm", "", &Some(payload.clone()), now - 100));

        assert!(
            !dir.join("packages.json").exists(),
            "the oldest entry is evicted first"
        );
        assert!(dir.join("theme.json").exists());
        assert!(dir.join("wm.json").exists());
        assert_eq!(manage::read_evictions(&dir), 1);

        // What survived is still served.
        let (value, cached): (Option<String>, bool) = cache.resolve("theme", "", || None);
        assert!(cached);
        assert_eq!(value, Some(payload.clone()));

        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn the_size_cap_reclaims_expired_entries_before_evicting_live_ones() {
        let now = unix_now();
        let payload = "p".repeat(60);
        let measured = unique_dir("cap_measure_expired");
        let packages_size = entry_size(&measured, "packages", "tiny", &payload, now - 10);
        let wm_size = entry_size(&measured, "wm", "", &payload, now - 5);
        fs::remove_dir_all(&measured).unwrap();

        let dir = unique_dir("cap_reclaim");
        let cache = cache_with_cap(&dir, packages_size + wm_size);
        // `theme` lives for an hour, so this entry is long expired.
        cache.store("theme", "", &Some(payload.clone()), now - 100_000);
        cache.store("packages", "tiny", &Some(payload.clone()), now - 10);
        assert!(cache.store("wm", "", &Some(payload.clone()), now - 5));

        assert!(
            !dir.join("theme.json").exists(),
            "an expired entry is reclaimed before a live one is evicted"
        );
        assert!(dir.join("packages.json").exists());
        assert!(dir.join("wm.json").exists());
        assert_eq!(manage::read_evictions(&dir), 0);

        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn an_entry_larger_than_the_cap_is_never_written() {
        let dir = unique_dir("cap_single");
        let cache = cache_with_cap(&dir, 64);
        let calls = Cell::new(0);
        let value = "v".repeat(200);

        let (first, cached): (Option<String>, bool) = cache.resolve("packages", "tiny", || {
            calls.set(calls.get() + 1);
            Some(value.clone())
        });
        assert!(!cached);
        assert_eq!(first, Some(value.clone()));
        assert!(
            !packages_json(&dir).exists(),
            "an entry the cap cannot hold must not be written"
        );

        let (_, cached): (Option<String>, bool) =
            cache.resolve("packages", "tiny", || Some(value.clone()));
        assert!(!cached, "the next run collects live again");
        assert_eq!(calls.get(), 1);

        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn a_zero_size_cap_stops_the_cache_from_writing() {
        let dir = unique_dir("cap_zero");
        let cache = cache_with_cap(&dir, 0);
        let (value, cached): (Option<String>, bool) =
            cache.resolve("packages", "tiny", || Some("live".to_string()));
        assert!(!cached);
        assert_eq!(value, Some("live".to_string()));
        assert!(
            !packages_json(&dir).exists(),
            "a zero cap must never write an entry"
        );
    }

    /// A file for a collector that is never cached is dead weight: the cap may
    /// reclaim it, but the value must still be collected live.
    #[test]
    fn a_capped_write_reclaims_foreign_files_without_serving_them() {
        let now = unix_now();
        let payload = "p".repeat(40);
        let measured = unique_dir("cap_measure_foreign");
        let packages_size = entry_size(&measured, "packages", "tiny", &payload, now);
        fs::remove_dir_all(&measured).unwrap();

        let dir = unique_dir("cap_foreign");
        fs::create_dir_all(&dir).unwrap();
        let foreign = r#"{"schema":1,"collector":"disk","variant":"","created_unix":9999999999,"payload":"1%"}"#;
        fs::write(dir.join("disk.json"), foreign).unwrap();
        let foreign_size = fs::metadata(dir.join("disk.json")).unwrap().len();

        let cache = cache_with_cap(&dir, packages_size.max(foreign_size) + 1);
        cache.store("packages", "tiny", &Some(payload.clone()), now);

        assert!(
            !dir.join("disk.json").exists(),
            "a never-cached collector's file is reclaimable"
        );
        assert!(dir.join("packages.json").exists());

        let (value, cached): (Option<String>, bool) =
            cache.resolve("disk", "", || Some("42%".to_string()));
        assert!(!cached);
        assert_eq!(value, Some("42%".to_string()));

        fs::remove_dir_all(dir).unwrap();
    }

    /// The shipped invariant: no dynamic value is ever served from disk. This
    /// set is a tripwire — adding a collector here is a deliberate decision.
    #[test]
    fn only_static_collectors_are_ever_cacheable() {
        let mut names: Vec<&str> = CACHEABLE.iter().map(|(name, _)| *name).collect();
        names.sort_unstable();
        assert_eq!(names, ["packages", "theme", "wm", "wsl"]);

        for (name, ttl) in CACHEABLE {
            assert!(*ttl > 0, "{name} must have a real TTL");
            assert_eq!(default_ttl_seconds(name), Some(*ttl));
        }
    }
}
