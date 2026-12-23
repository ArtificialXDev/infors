//! Implementation of the `infors cache` subcommand family.
//!
//! The subcommands answer "what is on disk, how big is it, and how do I get rid
//! of it" without ever touching a cached value that a run would serve. Parsing
//! is free of side effects so the grammar can be unit tested on its own.

use super::{CACHEABLE, CacheConfig, default_ttl_seconds, manage, unix_now};
use crate::config::{self, diagnostics, settings::CacheSection};
use crate::modules::helper::CliOverrides;
use std::path::Path;

/// One `infors cache` action, as `--help` and the completion scripts describe it.
pub struct ActionInfo {
    pub name: &'static str,
    pub summary: &'static str,
    /// Options that only apply to this action.
    pub options: &'static [&'static str],
}

/// Every action under `infors cache`, in documentation order.
pub const ACTIONS: &[ActionInfo] = &[
    ActionInfo {
        name: "stats",
        summary: "Report what is cached, its size, age, TTL and state",
        options: &[],
    },
    ActionInfo {
        name: "clear",
        summary: "Delete cached entries",
        options: &["--collector", "--all", "--yes"],
    },
    ActionInfo {
        name: "prune",
        summary: "Remove expired, corrupt and older-schema entries",
        options: &[],
    },
];

/// The action names on their own.
pub fn subcommand_names() -> Vec<&'static str> {
    ACTIONS.iter().map(|action| action.name).collect()
}

/// One of the actions under `infors cache`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    /// Report what is cached, per collector.
    Stats,
    /// Delete the entries of the selected collectors.
    Clear,
    /// Reclaim entries that can never be served again.
    Prune,
}

impl Action {
    fn parse(name: &str) -> Option<Self> {
        match name {
            "stats" => Some(Self::Stats),
            "clear" => Some(Self::Clear),
            "prune" => Some(Self::Prune),
            _ => None,
        }
    }

    /// The canonical spelling of this action.
    pub fn name(self) -> &'static str {
        match self {
            Self::Stats => "stats",
            Self::Clear => "clear",
            Self::Prune => "prune",
        }
    }
}

/// A parsed `infors cache <action> [options]` invocation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CacheCommand {
    pub action: Action,
    /// `--collector <name>`, repeatable and comma-separated.
    pub collectors: Vec<String>,
    /// `--all`: every collector.
    pub all: bool,
    /// `--yes`: clear everything when no target was given.
    pub yes: bool,
}

/// Parses the arguments that follow `cache`.
///
/// `Ok(None)` means the caller should print the subcommand help. `Err` carries
/// a one-line usage message.
pub fn parse(args: &[String]) -> Result<Option<CacheCommand>, String> {
    let Some(first) = args.first() else {
        return Ok(None);
    };

    if args
        .iter()
        .any(|arg| matches!(arg.as_str(), "--help" | "-h" | "help"))
    {
        return Ok(None);
    }

    let action = Action::parse(first).ok_or_else(|| {
        let hint = diagnostics::suggest(first, &subcommand_names())
            .map(|suggestion| format!(" (did you mean `{suggestion}`?)"))
            .unwrap_or_default();
        format!(
            "unknown subcommand `{first}`{hint} — expected one of: {}",
            subcommand_names().join(", ")
        )
    })?;

    let mut command = CacheCommand {
        action,
        collectors: Vec::new(),
        all: false,
        yes: false,
    };

    let mut args = args[1..].iter();
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--collector" => {
                let value = args
                    .next()
                    .ok_or_else(|| "--collector requires a collector name".to_string())?;
                for name in value.split(',') {
                    let name = name.trim();
                    if !name.is_empty() && !command.collectors.iter().any(|seen| seen == name) {
                        command.collectors.push(name.to_string());
                    }
                }
            }
            "--all" => command.all = true,
            "--yes" | "-y" => command.yes = true,
            other => {
                return Err(format!(
                    "unknown option `{other}` for `infors cache {}`",
                    command.action.name()
                ));
            }
        }
    }

    if command.action != Action::Clear {
        if !command.collectors.is_empty() {
            return Err("--collector only applies to `infors cache clear`".to_string());
        }
        if command.all {
            return Err("--all only applies to `infors cache clear`".to_string());
        }
        if command.yes {
            return Err("--yes only applies to `infors cache clear`".to_string());
        }
    }

    if command.all && !command.collectors.is_empty() {
        return Err("use either --all or --collector, not both".to_string());
    }

    Ok(Some(command))
}

/// Runs a parsed command, printing to stdout/stderr and returning an exit code.
pub fn run(command: &CacheCommand, overrides: &CliOverrides) -> i32 {
    let config = management_config(overrides);
    let Some(dir) = config.resolve_dir() else {
        eprintln!("❌ Could not resolve a cache directory; pass --cache-dir <path>");
        return 1;
    };

    match command.action {
        Action::Stats => stats(&config, &dir),
        Action::Clear => clear(command, &config, &dir),
        Action::Prune => prune(&config, &dir),
    }
}

/// The cache settings these commands act with.
///
/// Management is explicit, so `--no-cache` (which keeps the *display* run off
/// the cache) does not blank these commands out; a config file that cannot be
/// parsed falls back to the built-in TTLs with a warning instead of failing.
fn management_config(overrides: &CliOverrides) -> CacheConfig {
    let section = if overrides.use_defaults {
        CacheSection::default()
    } else {
        let path = config::active_config_path(overrides.config_path.as_deref());
        if !path.exists() {
            if overrides.config_path.is_some() {
                eprintln!(
                    "⚠️ No config at {}; using the built-in cache defaults",
                    path.display()
                );
            }
            CacheSection::default()
        } else {
            match config::load_config_at(overrides.config_path.as_deref()) {
                Ok(config) => config.cache,
                Err(err) => {
                    eprintln!("⚠️ {err}");
                    eprintln!("   using the built-in cache defaults");
                    CacheSection::default()
                }
            }
        }
    };

    CacheConfig::from_config(&section, false, false, overrides.cache_dir.as_deref())
}

fn stats(config: &CacheConfig, dir: &Path) -> i32 {
    let scan = manage::scan(dir, &config.ttl_seconds, unix_now());
    let evictions = manage::read_evictions(dir);
    print!(
        "{}",
        manage::render_stats(&scan, config.enabled, config.max_bytes, evictions)
    );
    0
}

fn clear(command: &CacheCommand, config: &CacheConfig, dir: &Path) -> i32 {
    let now = unix_now();
    let scan = manage::scan(dir, &config.ttl_seconds, now);

    // `--yes` on its own means "yes, everything"; without either a target or
    // --yes the command reports what it would remove instead of guessing.
    let all = command.all || (command.collectors.is_empty() && command.yes);

    if command.collectors.is_empty() && !all {
        println!("cache dir: {}", dir.display());
        println!(
            "would remove: {}, {}B",
            manage::plural(scan.total_entries, "entry", "entries"),
            scan.total_bytes
        );
        println!(
            "❌ Nothing was deleted: pass --all (or --yes) to clear everything, or --collector <name> to pick a collector"
        );
        return 1;
    }

    if !all {
        for name in &command.collectors {
            let on_disk = scan.entries.iter().any(|entry| &entry.collector == name);
            if !on_disk && default_ttl_seconds(name).is_none() {
                println!("❌ Unknown collector `{name}`");
                println!(
                    "   cached collectors: {}",
                    CACHEABLE
                        .iter()
                        .map(|(name, _)| *name)
                        .collect::<Vec<_>>()
                        .join(", ")
                );
                return 1;
            }
        }
    }

    let targets = if all {
        None
    } else {
        Some(command.collectors.as_slice())
    };
    let report = manage::clear(dir, targets, &config.ttl_seconds, now);

    println!("cache dir: {}", dir.display());
    if report.dir_missing {
        println!("cleared: 0 entries, 0B (the cache directory does not exist)");
        return 0;
    }

    let detail = if report.collectors.is_empty() {
        String::new()
    } else {
        format!(" ({})", report.collectors.join(", "))
    };
    println!(
        "cleared: {}, {}B{detail}",
        manage::plural(report.removed, "entry", "entries"),
        report.removed_bytes
    );
    if report.failed > 0 {
        eprintln!(
            "⚠️ {} could not be removed",
            manage::plural(report.failed, "entry", "entries")
        );
        return 1;
    }
    0
}

fn prune(config: &CacheConfig, dir: &Path) -> i32 {
    let report = manage::prune(dir, &config.ttl_seconds, unix_now());

    if report.dir_missing {
        println!("cache dir: {} (missing)", dir.display());
    } else {
        println!("cache dir: {}", dir.display());
    }
    println!("{}", manage::prune_summary(&report));
    if report.failed > 0 {
        eprintln!(
            "⚠️ {} could not be removed",
            manage::plural(report.failed, "entry", "entries")
        );
        return 1;
    }
    0
}

/// The `infors cache --help` text.
pub fn help() -> &'static str {
    r#"🧠 infors cache — see what is cached, and reclaim the space

USAGE:
  infors cache <SUBCOMMAND> [OPTIONS]

SUBCOMMANDS:
  stats   Per-collector entries, bytes, oldest/newest age, TTL and state
  prune   Remove expired, corrupt and older-schema entries
  clear   Delete cached entries (--all, or --collector <name>)

OPTIONS:
      --collector <name>  (clear) collector to delete; repeatable, comma-separated
      --all               (clear) delete every cached entry
  -y, --yes               (clear) delete everything when no target is given
  -h, --help              Show this help message and exit

GLOBAL:
      --cache-dir <path>  Act on this directory instead of the configured one
      --no-config         Ignore the config file and use the built-in TTLs

NOTES:
  An entry is only ever an optimization, so deleting one costs nothing but a
  live collection on the next run. Nothing outside the cache directory is
  touched, and a missing cache directory reports as empty, never as an error.

EXAMPLES:
  infors cache stats                       📊 What is cached, and how big?
  infors cache prune                       🧹 Reclaim expired and corrupt entries
  infors cache clear --all                 🗑️  Delete everything
  infors cache clear --collector packages  🗑️  Delete one collector
"#
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_utils::TempDir;

    fn args(items: &[&str]) -> Vec<String> {
        items.iter().map(|item| item.to_string()).collect()
    }

    fn command(items: &[&str]) -> CacheCommand {
        parse(&args(items))
            .expect("parses")
            .expect("an action is present")
    }

    /// Overrides that act on `dir` with the built-in TTLs.
    fn overrides_for(dir: &Path) -> CliOverrides {
        CliOverrides {
            use_defaults: true,
            cache_dir: Some(dir.to_str().expect("utf-8 path").to_string()),
            ..CliOverrides::default()
        }
    }

    fn entry(collector: &str, created: u64) -> String {
        format!(
            r#"{{"schema":1,"collector":"{collector}","variant":"","created_unix":{created},"payload":"1"}}"#
        )
    }

    #[test]
    fn parses_every_subcommand() {
        for name in subcommand_names() {
            assert_eq!(command(&[name]).action.name(), name);
        }
    }

    #[test]
    fn bare_cache_asks_for_help() {
        assert!(parse(&[]).expect("ok").is_none());
        assert!(parse(&args(&["--help"])).expect("ok").is_none());
        assert!(parse(&args(&["stats", "--help"])).expect("ok").is_none());
    }

    #[test]
    fn rejects_unknown_subcommand_with_a_suggestion() {
        let err = parse(&args(&["stat"])).expect_err("should fail");
        assert!(err.contains("unknown subcommand `stat`"), "{err}");
        assert!(err.contains("did you mean `stats`"), "{err}");
    }

    #[test]
    fn validates_flag_scope_and_conflicts() {
        assert!(parse(&args(&["stats", "--all"])).is_err());
        assert!(parse(&args(&["prune", "--yes"])).is_err());
        assert!(parse(&args(&["stats", "--collector", "theme"])).is_err());
        assert!(parse(&args(&["clear", "--all", "--collector", "theme"])).is_err());
        assert!(parse(&args(&["clear", "--collector"])).is_err());
        assert!(parse(&args(&["clear", "--bogus"])).is_err());
        assert!(parse(&args(&["clear", "--all"])).is_ok());
    }

    #[test]
    fn collectors_accept_a_repeated_and_comma_separated_list() {
        let parsed = command(&["clear", "--collector", "theme,wm", "--collector", "theme"]);
        assert_eq!(
            parsed.collectors,
            vec!["theme".to_string(), "wm".to_string()]
        );
    }

    #[test]
    fn clearing_without_a_target_refuses_and_keeps_everything() {
        let dir = TempDir::new("cache-cli-refuse");
        let cache = dir.write("cache/packages.json", &entry("packages", 1));
        let root = cache.parent().expect("cache dir");

        assert_eq!(run(&command(&["clear"]), &overrides_for(root)), 1);
        assert!(cache.exists(), "a refusal must not delete anything");
    }

    #[test]
    fn yes_without_a_target_clears_everything() {
        let dir = TempDir::new("cache-cli-yes");
        let cache = dir.write("cache/packages.json", &entry("packages", 1));
        let root = cache.parent().expect("cache dir");

        assert_eq!(run(&command(&["clear", "--yes"]), &overrides_for(root)), 0);
        assert!(!cache.exists());
    }

    #[test]
    fn a_named_collector_clears_only_that_collector() {
        let dir = TempDir::new("cache-cli-one");
        let theme = dir.write("cache/theme.json", &entry("theme", 1));
        let packages = dir.write("cache/packages.json", &entry("packages", 1));
        let root = theme.parent().expect("cache dir");

        assert_eq!(
            run(
                &command(&["clear", "--collector", "theme"]),
                &overrides_for(root)
            ),
            0
        );
        assert!(!theme.exists());
        assert!(packages.exists());
    }

    /// Names are only ever compared with file stems, never joined into a path,
    /// so a traversal attempt cannot reach outside the cache directory.
    #[test]
    fn an_unknown_collector_is_a_usage_error_and_deletes_nothing() {
        let dir = TempDir::new("cache-cli-escape");
        let cache = dir.write("cache/packages.json", &entry("packages", 1));
        let outside = dir.write("escape.json", &entry("packages", 1));
        let root = cache.parent().expect("cache dir");

        assert_eq!(
            run(
                &command(&["clear", "--collector", "../escape"]),
                &overrides_for(root)
            ),
            1
        );
        assert!(outside.exists(), "nothing outside the cache dir is deleted");
        assert!(cache.exists());
    }

    #[test]
    fn prune_reclaims_expired_entries_only() {
        let dir = TempDir::new("cache-cli-prune");
        let live = dir.write(
            "cache/packages.json",
            &entry("packages", crate::cache::unix_now()),
        );
        let expired = dir.write("cache/wm.json", &entry("wm", 1));
        let root = live.parent().expect("cache dir");

        assert_eq!(run(&command(&["prune"]), &overrides_for(root)), 0);
        assert!(live.exists());
        assert!(!expired.exists());
    }

    #[test]
    fn stats_succeeds_on_an_empty_and_a_missing_directory() {
        let dir = TempDir::new("cache-cli-stats");
        let marker = dir.write("cache/.keep", "");
        let root = marker.parent().expect("cache dir");

        assert_eq!(run(&command(&["stats"]), &overrides_for(root)), 0);
        assert_eq!(
            run(&command(&["stats"]), &overrides_for(&root.join("missing"))),
            0
        );
    }

    #[test]
    fn clear_and_prune_succeed_on_a_missing_directory() {
        let dir = TempDir::new("cache-cli-missing");
        let marker = dir.write("cache/.keep", "");
        let missing = marker.parent().expect("cache dir").join("missing");
        let overrides = overrides_for(&missing);

        assert_eq!(run(&command(&["clear", "--all"]), &overrides), 0);
        assert_eq!(run(&command(&["prune"]), &overrides), 0);
    }

    /// A reported removal failure must reach the exit code, not just stderr.
    #[cfg(unix)]
    #[test]
    fn clear_and_prune_fail_when_an_entry_cannot_be_removed() {
        use std::os::unix::fs::PermissionsExt;

        let dir = TempDir::new("cache-cli-remove-fails");
        let cache = dir.write("cache/packages.json", &entry("packages", 1));
        let root = cache.parent().expect("cache dir").to_path_buf();

        let lock = |mode: u32| {
            let mut perms = std::fs::metadata(&root).expect("metadata").permissions();
            perms.set_mode(mode);
            std::fs::set_permissions(&root, perms).expect("set permissions");
        };
        lock(0o555);

        let clear_code = run(&command(&["clear", "--all"]), &overrides_for(&root));
        let prune_code = run(&command(&["prune"]), &overrides_for(&root));

        lock(0o755);
        assert_eq!(clear_code, 1);
        assert_eq!(prune_code, 1);
        assert!(cache.exists(), "the entry that could not be removed stays");
    }
}
