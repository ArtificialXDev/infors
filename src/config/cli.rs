//! Implementation of the `infors config` subcommand family.
//!
//! The subcommands make the JSONC config file inspectable and repairable from
//! the terminal: where it lives, whether it parses, what it resolves to, and
//! how to edit it. Parsing is kept free of side effects so the grammar can be
//! unit tested without touching the filesystem.

use super::{
    active_config_path, diagnostics, diagnostics::CheckOutcome, settings, settings::Config,
};
use crate::modules::helper::CliOverrides;
use std::io;
use std::path::{Path, PathBuf};
use std::process::Command;

/// One `infors config` action: its name, its one-line summary and the options
/// that only apply to it.
#[derive(Debug)]
pub struct ActionInfo {
    pub name: &'static str,
    pub summary: &'static str,
    pub options: &'static [&'static str],
}

/// Every `config` action, in the order shown by `infors config --help` and by
/// the shell completions.
pub const ACTIONS: &[ActionInfo] = &[
    ActionInfo {
        name: "path",
        summary: "Print the active config path",
        options: &["--shell"],
    },
    ActionInfo {
        name: "init",
        summary: "Write the default config if missing",
        options: &["--force"],
    },
    ActionInfo {
        name: "check",
        summary: "Validate the config and report errors",
        options: &[],
    },
    ActionInfo {
        name: "edit",
        summary: "Open the config in $VISUAL/$EDITOR",
        options: &[],
    },
    ActionInfo {
        name: "show",
        summary: "Print the effective merged config",
        options: &[],
    },
    ActionInfo {
        name: "schema",
        summary: "Print the bundled JSON Schema",
        options: &[],
    },
];

/// Every subcommand name, in the order shown by `infors config --help`.
pub fn subcommand_names() -> Vec<&'static str> {
    ACTIONS.iter().map(|action| action.name).collect()
}

/// One of the actions under `infors config`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    /// Print the active config path.
    Path,
    /// Write the default config when missing.
    Init,
    /// Parse and validate the active config.
    Check,
    /// Open the config in `$VISUAL` / `$EDITOR`.
    Edit,
    /// Print the effective, merged configuration as JSONC.
    Show,
    /// Print the bundled JSON Schema.
    Schema,
}

impl Action {
    fn parse(name: &str) -> Option<Self> {
        match name {
            "path" => Some(Self::Path),
            "init" => Some(Self::Init),
            "check" => Some(Self::Check),
            "edit" => Some(Self::Edit),
            "show" => Some(Self::Show),
            "schema" => Some(Self::Schema),
            _ => None,
        }
    }

    /// The canonical spelling of this action.
    pub fn name(self) -> &'static str {
        match self {
            Self::Path => "path",
            Self::Init => "init",
            Self::Check => "check",
            Self::Edit => "edit",
            Self::Show => "show",
            Self::Schema => "schema",
        }
    }
}

/// A parsed `infors config <action> [options]` invocation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConfigCommand {
    pub action: Action,
    /// `--config <path>` from either side of the `config` keyword.
    pub config_path: Option<String>,
    /// `--no-config`: ignore files and use built-in defaults.
    pub use_defaults: bool,
    /// `--shell`: print a shell `export` line instead of a bare path.
    pub shell: bool,
    /// `--force`: overwrite an existing config in `init`.
    pub force: bool,
}

/// Parses the arguments that follow `config`.
///
/// `Ok(None)` means the caller should print the subcommand help. `Err` carries
/// a one-line usage message.
pub fn parse(
    args: &[String],
    base_path: Option<&str>,
    use_defaults: bool,
) -> Result<Option<ConfigCommand>, String> {
    let Some(first) = args.first() else {
        return Ok(None);
    };

    if args
        .iter()
        .any(|arg| matches!(arg.as_str(), "--help" | "-h" | "help"))
    {
        return Ok(None);
    }

    let names = subcommand_names();
    let action = Action::parse(first).ok_or_else(|| {
        let hint = diagnostics::suggest(first, &names)
            .map(|suggestion| format!(" (did you mean `{suggestion}`?)"))
            .unwrap_or_default();
        format!(
            "unknown subcommand `{first}`{hint} — expected one of: {}",
            names.join(", ")
        )
    })?;

    let mut command = ConfigCommand {
        action,
        config_path: base_path.map(str::to_string),
        use_defaults,
        shell: false,
        force: false,
    };

    let mut args = args[1..].iter();
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--shell" => command.shell = true,
            "--force" | "-f" => command.force = true,
            "--config" => {
                let value = args
                    .next()
                    .ok_or_else(|| "--config requires a path".to_string())?;
                command.config_path = Some(value.clone());
            }
            "--no-config" => command.use_defaults = true,
            other => {
                return Err(format!(
                    "unknown option `{other}` for `infors config {}`",
                    command.action.name()
                ));
            }
        }
    }

    if command.shell && command.action != Action::Path {
        return Err("--shell only applies to `infors config path`".to_string());
    }
    if command.force && command.action != Action::Init {
        return Err("--force only applies to `infors config init`".to_string());
    }

    Ok(Some(command))
}

/// Runs a parsed command, printing to stdout/stderr and returning an exit code.
pub fn run(command: &ConfigCommand, overrides: &CliOverrides) -> i32 {
    match command.action {
        Action::Path => {
            print_path(command);
            0
        }
        Action::Init => init(command),
        Action::Check => check(command),
        Action::Edit => edit(command),
        Action::Show => show(command, overrides),
        Action::Schema => {
            print!("{}", super::SCHEMA_JSON);
            if !super::SCHEMA_JSON.ends_with('\n') {
                println!();
            }
            0
        }
    }
}

fn print_path(command: &ConfigCommand) {
    let path = active_config_path(command.config_path.as_deref());
    if command.shell
        && let Some(base) = path.parent().and_then(Path::parent)
    {
        println!(
            "export XDG_CONFIG_HOME={}",
            shell_quote(&base.display().to_string())
        );
        return;
    }
    println!("{}", path.display());
}

fn init(command: &ConfigCommand) -> i32 {
    if command.config_path.is_some() {
        eprintln!("⚠️ `config init` always writes the default location; ignoring --config");
    }
    let path = active_config_path(None);

    match super::write_default_config(command.force) {
        Ok(true) => {
            println!("✔️ Wrote default config: {}", path.display());
            0
        }
        Ok(false) => {
            println!("✔️ Config already exists: {}", path.display());
            println!("   use `infors config init --force` to overwrite it with the defaults");
            0
        }
        Err(err) => {
            eprintln!("❌ Could not write {}: {err}", path.display());
            1
        }
    }
}

fn check(command: &ConfigCommand) -> i32 {
    let path = active_config_path(command.config_path.as_deref());

    let source = match std::fs::read_to_string(&path) {
        Ok(source) => source,
        Err(err) if err.kind() == io::ErrorKind::NotFound => {
            eprintln!("❌ No config file at {}", path.display());
            eprintln!("   hint: run `infors config init` to create one, or pass --config <path>");
            return 1;
        }
        Err(err) => {
            eprintln!("❌ Could not read {}: {err}", path.display());
            return 1;
        }
    };

    match diagnostics::check(&source) {
        CheckOutcome::Ok {
            warnings,
            flags,
            modules,
        } => {
            if warnings.is_empty() {
                println!(
                    "✔️ Config OK: {} ({flags} flags keys, {modules} modules)",
                    path.display()
                );
            } else {
                println!(
                    "✔️ Config OK with {} warning(s): {}",
                    warnings.len(),
                    path.display()
                );
                for warning in &warnings {
                    match (warning.line, warning.column) {
                        (Some(line), Some(column)) => {
                            eprintln!("⚠️ {}:{line}:{column} {}", path.display(), warning.message)
                        }
                        _ => eprintln!("⚠️ {}", warning.message),
                    }
                }
            }
            0
        }
        CheckOutcome::Failed {
            line,
            column,
            key,
            message,
            hint,
        } => {
            eprintln!("❌ {}:{line}:{column}", path.display());
            if let Some(key) = key {
                eprintln!("   key:   {key}");
            }
            eprintln!("   error: {message}");
            eprintln!("   hint:  {hint}");
            1
        }
    }
}

fn edit(command: &ConfigCommand) -> i32 {
    let path = active_config_path(command.config_path.as_deref());

    let Some((program, extra_args)) = editor_command() else {
        eprintln!("❌ No editor configured (set $VISUAL or $EDITOR).");
        eprintln!("   Edit this file directly instead: {}", path.display());
        return 1;
    };

    if !path.exists()
        && let Err(err) = write_default_at(&path)
    {
        eprintln!("❌ Could not create {}: {err}", path.display());
        return 1;
    }

    let status = Command::new(&program).args(&extra_args).arg(&path).status();

    match status {
        Ok(status) if status.success() => 0,
        Ok(status) => {
            eprintln!("❌ {} exited with {status}", program.display());
            1
        }
        Err(err) => {
            eprintln!("❌ Could not run {}: {err}", program.display());
            eprintln!("   Edit this file directly instead: {}", path.display());
            1
        }
    }
}

fn write_default_at(path: &Path) -> io::Result<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    std::fs::write(path, super::defaults::DEFAULT_CONFIG)
}

/// Resolves the editor from `$VISUAL`, then `$EDITOR`.
fn editor_command() -> Option<(PathBuf, Vec<String>)> {
    for key in ["VISUAL", "EDITOR"] {
        let Some(value) = std::env::var_os(key) else {
            continue;
        };
        let value = value.to_string_lossy().trim().to_string();
        if value.is_empty() {
            continue;
        }
        let mut words = split_command(&value).into_iter();
        let program = PathBuf::from(words.next()?);
        return Some((program, words.collect()));
    }
    None
}

/// Quotes a value for a POSIX shell, including a path that contains `$`,
/// backticks, quotes, or spaces.
fn shell_quote(value: &str) -> String {
    format!("'{}'", value.replace('\'', "'\\''"))
}

/// Splits an editor command into words, honoring quotes and backslash escapes.
///
/// `VISUAL` values such as `"/opt/My Editor/bin/editor" --wait` must survive as
/// one executable plus one argument, while Windows paths like
/// `C:\Windows\notepad.exe` keep their separators: a backslash only escapes a
/// quote, another backslash, or whitespace, and is literal everywhere else.
fn split_command(value: &str) -> Vec<String> {
    let mut words = Vec::new();
    let mut current = String::new();
    let mut started = false;
    let mut quote: Option<char> = None;
    let mut chars = value.chars().peekable();

    while let Some(character) = chars.next() {
        if let Some(active) = quote {
            if character == active {
                quote = None;
            } else if active == '"'
                && character == '\\'
                && chars.peek() == Some(&'"')
                && let Some(escaped) = chars.next()
            {
                current.push(escaped);
            } else {
                current.push(character);
            }
            started = true;
            continue;
        }

        match character {
            '"' | '\'' => {
                quote = Some(character);
                started = true;
            }
            '\\' => match chars.peek().copied() {
                Some(next) if matches!(next, '"' | '\'') || next.is_whitespace() => {
                    chars.next();
                    current.push(next);
                    started = true;
                }
                _ => {
                    current.push('\\');
                    started = true;
                }
            },
            _ if character.is_whitespace() => {
                if started {
                    words.push(std::mem::take(&mut current));
                    started = false;
                }
            }
            _ => {
                current.push(character);
                started = true;
            }
        }
    }

    if started {
        words.push(current);
    }

    words
}

fn show(command: &ConfigCommand, overrides: &CliOverrides) -> i32 {
    let (config, source) = match effective_config(command, overrides) {
        Ok(result) => result,
        Err(err) => {
            eprintln!("❌ {err}");
            eprintln!("   hint: run `infors config check` to locate the problem");
            return 1;
        }
    };

    let body = match serde_json::to_string_pretty(&config) {
        Ok(body) => body,
        Err(err) => {
            eprintln!("❌ Could not render the configuration: {err}");
            return 1;
        }
    };

    println!("// Effective infors configuration: defaults <- {source} <- CLI flags");
    println!("{body}");
    0
}

/// Resolves what actually runs: built-in defaults, then the file, then flags.
fn effective_config(
    command: &ConfigCommand,
    overrides: &CliOverrides,
) -> Result<(Config, String), String> {
    // A missing default config is not an error here: a fresh install runs on
    // the built-in defaults, and `show` should display exactly that. An
    // explicit `--config` path that does not exist still fails loudly.
    let active_path = active_config_path(command.config_path.as_deref());
    let mut config =
        if command.use_defaults || (command.config_path.is_none() && !active_path.exists()) {
            super::default_config()
        } else {
            super::load_config_at(command.config_path.as_deref())?
        };

    if config.layout.is_empty() {
        config.layout = super::default_layout();
    }
    if config.logo.is_none() {
        config.logo = Some(settings::Logo::default());
    }
    if config.schema.is_none() {
        config.schema = Some(super::SCHEMA_URL.to_string());
    }
    if overrides.no_theme {
        config.theme = Some(crate::modules::theme::DEFAULT_THEME_NAME.to_string());
    } else if let Some(theme) = &overrides.theme {
        config.theme = Some(theme.clone());
    } else if config.theme.is_none() {
        config.theme = Some(crate::modules::theme::DEFAULT_THEME_NAME.to_string());
    }

    let mut flags = config.flags.clone();
    crate::apply_flag_overrides(&mut flags, overrides)?;
    config.flags = flags;

    let mut layout = config.layout.clone();
    if let Some(names) = &overrides.modules {
        layout = names
            .iter()
            .map(|name| {
                settings::LayoutItem::Module(settings::ModuleEntry {
                    module_type: Some(name.clone()),
                    ..Default::default()
                })
            })
            .collect();
    }
    crate::apply_layout_overrides(&mut layout, overrides);
    config.layout = layout;

    let source = if command.use_defaults || !active_path.exists() {
        "built-in defaults".to_string()
    } else {
        active_path.display().to_string()
    };

    Ok((config, source))
}

/// The `infors config --help` text.
pub fn help() -> &'static str {
    r#"🧠 infors config — inspect and repair your config.jsonc

USAGE:
  infors config <SUBCOMMAND> [OPTIONS]

SUBCOMMANDS:
  path          Print the active config path (--shell for an export line)
  init          Write the default config when missing (--force to overwrite)
  check         Parse the config and report OK, or a precise error with line:column
  edit          Open the config in $VISUAL / $EDITOR
  show          Print the effective merged config (defaults + file + --flags) as JSONC
  schema        Print the bundled JSON Schema

OPTIONS:
      --config <path>  Use a specific config file
      --no-config      Ignore config files and use built-in defaults
      --shell          (path) print `export XDG_CONFIG_HOME=...`
  -f, --force          (init) overwrite an existing config with the defaults
  -h, --help           Show this help message and exit

EXAMPLES:
  infors config path                 📍 Where is my config?
  infors config check                ✅ Does it parse?
  infors config init                 🔧 Create it if missing
  infors config show                 👀 What values actually run?
  infors config show --memory-unit gib  🔬 …including this flag
  infors config schema               🧾 Feed it to your editor/LSP
  infors config edit                 ✏️  Change it in $EDITOR
"#
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(items: &[&str]) -> Vec<String> {
        items.iter().map(|item| item.to_string()).collect()
    }

    #[test]
    fn parses_every_subcommand() {
        for name in &subcommand_names() {
            let parsed = parse(&args(&[name]), None, false)
                .expect("parse succeeds")
                .expect("action present");
            assert_eq!(parsed.action.name(), *name);
        }
    }

    #[test]
    fn bare_config_asks_for_help() {
        assert!(parse(&[], None, false).expect("ok").is_none());
        assert!(
            parse(&args(&["--help"]), None, false)
                .expect("ok")
                .is_none()
        );
    }

    #[test]
    fn rejects_unknown_subcommand_with_suggestion() {
        let err = parse(&args(&["chek"]), None, false).expect_err("should fail");
        assert!(err.contains("unknown subcommand `chek`"));
        assert!(err.contains("did you mean `check`"));
    }

    #[test]
    fn carries_config_flag_from_before_the_subcommand() {
        let parsed = parse(&args(&["check"]), Some("/tmp/custom.jsonc"), false)
            .expect("ok")
            .expect("action");
        assert_eq!(parsed.config_path.as_deref(), Some("/tmp/custom.jsonc"));
    }

    #[test]
    fn accepts_flags_after_the_subcommand() {
        let parsed = parse(&args(&["show", "--config", "/tmp/x.jsonc"]), None, false)
            .expect("ok")
            .expect("action");
        assert_eq!(parsed.config_path.as_deref(), Some("/tmp/x.jsonc"));
    }

    #[test]
    fn validates_flag_scope() {
        assert!(parse(&args(&["init", "--shell"]), None, false).is_err());
        assert!(parse(&args(&["check", "--force"]), None, false).is_err());
        assert!(parse(&args(&["path", "--shell"]), None, false).is_ok());
        assert!(parse(&args(&["init", "--force"]), None, false).is_ok());
    }

    #[test]
    fn rejects_unknown_option() {
        let err = parse(&args(&["show", "--json"]), None, false).expect_err("should fail");
        assert!(err.contains("unknown option `--json`"));
    }

    #[test]
    fn missing_config_value_is_an_error() {
        let err = parse(&args(&["check", "--config"]), None, false).expect_err("should fail");
        assert!(err.contains("requires a path"));
    }

    #[test]
    fn shell_quote_escapes_metacharacters() {
        assert_eq!(shell_quote("/home/you/.config"), "'/home/you/.config'");
        assert_eq!(
            shell_quote("/tmp/a b/$(rm -rf ~)/`id`"),
            "'/tmp/a b/$(rm -rf ~)/`id`'"
        );
        assert_eq!(shell_quote("/tmp/it's"), "'/tmp/it'\\''s'");
    }

    #[test]
    fn split_command_honors_quotes() {
        assert_eq!(
            split_command("\"/opt/My Editor/bin/editor\" --wait"),
            vec!["/opt/My Editor/bin/editor", "--wait"]
        );
        assert_eq!(
            split_command("'/opt/my editor' --wait 'a b'"),
            vec!["/opt/my editor", "--wait", "a b"]
        );
        assert_eq!(split_command("  nano  "), vec!["nano"]);
        assert_eq!(split_command("code --wait"), vec!["code", "--wait"]);
        assert_eq!(
            split_command(r"C:\Windows\notepad.exe"),
            vec![r"C:\Windows\notepad.exe"]
        );
        assert_eq!(
            split_command(r#""C:\Tools\code.exe" --wait"#),
            vec![r"C:\Tools\code.exe", "--wait"]
        );
        assert_eq!(
            split_command(r"C:\Program\ Files\editor.exe"),
            vec![r"C:\Program Files\editor.exe"]
        );
        assert_eq!(
            split_command(r"\\server\share\editor.exe"),
            vec![r"\\server\share\editor.exe"]
        );
        assert_eq!(
            split_command(r#""\\server\share\editor.exe" --wait"#),
            vec![r"\\server\share\editor.exe", "--wait"]
        );
        assert_eq!(
            split_command(r#""a \"quoted\" b" c"#),
            vec![r#"a "quoted" b"#, "c"]
        );
    }

    #[test]
    fn quoted_editor_path_is_kept_whole() {
        use crate::test_utils::EnvLock;

        let lock = EnvLock::acquire(&["VISUAL", "EDITOR"]);
        lock.set_var("VISUAL", "\"/opt/My Editor/bin/editor\" --wait");
        let (program, extra) = editor_command().expect("editor resolved");
        assert_eq!(program, PathBuf::from("/opt/My Editor/bin/editor"));
        assert_eq!(extra, vec!["--wait".to_string()]);
    }

    #[test]
    fn help_after_an_action_shows_the_help() {
        for name in &subcommand_names() {
            assert!(
                parse(&args(&[name, "--help"]), None, false)
                    .expect("help is not an error")
                    .is_none(),
                "`infors config {name} --help` should print help"
            );
        }
    }

    #[test]
    fn editor_prefers_visual_over_editor() {
        use crate::test_utils::EnvLock;

        let lock = EnvLock::acquire(&["VISUAL", "EDITOR"]);
        lock.remove_var("VISUAL");
        lock.set_var("EDITOR", "nano");
        assert_eq!(
            editor_command().map(|(program, _)| program),
            Some(PathBuf::from("nano"))
        );

        lock.set_var("VISUAL", "code --wait");
        let (program, extra) = editor_command().expect("editor resolved");
        assert_eq!(program, PathBuf::from("code"));
        assert_eq!(extra, vec!["--wait".to_string()]);

        lock.set_var("VISUAL", "  ");
        lock.remove_var("EDITOR");
        assert_eq!(editor_command(), None);
    }

    #[test]
    fn effective_config_uses_built_in_defaults() {
        let command = parse(&args(&["show"]), None, true)
            .expect("ok")
            .expect("action");
        let (config, source) =
            effective_config(&command, &CliOverrides::default()).expect("resolved");

        assert_eq!(source, "built-in defaults");
        assert_eq!(config.flags, settings::Flags::default());
        assert!(!config.layout.is_empty());
        assert!(config.logo.is_some());
        assert!(config.schema.is_some());

        let rendered = serde_json::to_string_pretty(&config).expect("serialize");
        assert!(rendered.contains("\"modules\""));
        assert!(rendered.contains("\"memory_unit\": \"mib\""));
        assert!(!rendered.contains(": null"));
    }

    #[test]
    fn effective_config_resolves_the_theme() {
        let command = parse(&args(&["show"]), None, true)
            .expect("ok")
            .expect("action");

        let (config, _) = effective_config(&command, &CliOverrides::default()).expect("ok");
        assert_eq!(
            config.theme.as_deref(),
            Some(crate::modules::theme::DEFAULT_THEME_NAME)
        );

        let mut overrides = CliOverrides {
            theme: Some("nord".to_string()),
            ..CliOverrides::default()
        };
        let (config, _) = effective_config(&command, &overrides).expect("ok");
        assert_eq!(config.theme.as_deref(), Some("nord"));

        overrides.no_theme = true;
        let (config, _) = effective_config(&command, &overrides).expect("ok");
        assert_eq!(
            config.theme.as_deref(),
            Some(crate::modules::theme::DEFAULT_THEME_NAME)
        );
    }

    #[test]
    fn effective_config_merges_file_over_defaults() {
        let dir = crate::test_utils::TempDir::new("show-merge");
        let path = dir.write(
            "config.jsonc",
            "{ flags: { memory_unit: \"gib\" }, modules: [ { type: \"cpu\" } ] }",
        );

        let command = parse(&args(&["show"]), Some(path.to_str().unwrap()), false)
            .expect("ok")
            .expect("action");
        let (config, source) = effective_config(&command, &CliOverrides::default()).expect("ok");

        assert!(source.ends_with("config.jsonc"));
        assert_eq!(config.flags.memory_unit, "gib");
        assert_eq!(config.flags.cpu_brand, settings::Flags::default().cpu_brand);
        assert_eq!(config.layout.len(), 1);
    }

    #[test]
    fn effective_config_applies_flags_and_module_filters() {
        let mut overrides = CliOverrides::default();
        overrides.flags.insert("memory_unit".into(), "gib".into());

        let command = parse(&args(&["show"]), None, true)
            .expect("ok")
            .expect("action");
        let (config, _) = effective_config(&command, &overrides).expect("ok");
        assert_eq!(config.flags.memory_unit, "gib");

        overrides.hide_modules.insert("song".into());
        let (filtered, _) = effective_config(&command, &overrides).expect("ok");
        assert!(filtered.layout.len() < config.layout.len());
    }

    /// Redirects the platform config directory into `dir`.
    ///
    /// `dirs` honours `XDG_CONFIG_HOME` on Linux and the BSDs, but on macOS it
    /// derives `~/Library/Application Support` from `HOME`, so the tests set
    /// whichever variable this platform actually reads.
    #[cfg(unix)]
    fn with_config_home(dir: &crate::test_utils::TempDir) -> crate::test_utils::EnvLock {
        let lock = if cfg!(target_os = "macos") {
            crate::test_utils::EnvLock::acquire(&["HOME"])
        } else {
            crate::test_utils::EnvLock::acquire(&["XDG_CONFIG_HOME"])
        };
        let path = dir.path().to_str().expect("utf-8 path");
        if cfg!(target_os = "macos") {
            lock.set_var("HOME", path);
        } else {
            lock.set_var("XDG_CONFIG_HOME", path);
        }
        lock
    }

    /// The root that `infors` puts its `infors/` directory under.
    #[cfg(unix)]
    fn config_root(dir: &crate::test_utils::TempDir) -> std::path::PathBuf {
        if cfg!(target_os = "macos") {
            dir.path().join("Library").join("Application Support")
        } else {
            dir.path().to_path_buf()
        }
    }

    #[cfg(unix)]
    #[test]
    fn init_writes_defaults_keeps_existing_and_honors_force() {
        let dir = crate::test_utils::TempDir::new("init");
        let _lock = with_config_home(&dir);
        let path = config_root(&dir).join("infors").join("config.jsonc");

        let init = parse(&args(&["init"]), None, false)
            .expect("ok")
            .expect("action");
        assert_eq!(run(&init, &CliOverrides::default()), 0);
        assert!(path.exists(), "init should create the config");

        std::fs::write(&path, "{ flags: { memory_unit: \"gib\" } }").expect("write custom");
        assert_eq!(run(&init, &CliOverrides::default()), 0);
        assert!(
            std::fs::read_to_string(&path)
                .expect("read")
                .contains("gib"),
            "init without --force must not overwrite"
        );

        let forced = parse(&args(&["init", "--force"]), None, false)
            .expect("ok")
            .expect("action");
        assert_eq!(run(&forced, &CliOverrides::default()), 0);
        let restored = std::fs::read_to_string(&path).expect("read");
        assert!(restored.contains("Unified configuration for infors"));
    }

    #[cfg(unix)]
    #[test]
    fn check_passes_valid_fixture_and_fails_broken_ones() {
        let dir = crate::test_utils::TempDir::new("check");
        let _lock = with_config_home(&dir);
        std::fs::create_dir_all(config_root(&dir).join("infors")).expect("create config dir");
        let path = config_root(&dir).join("infors").join("config.jsonc");

        std::fs::write(&path, "{ flags: { memory_unit: \"gib\" } }").expect("write valid");
        let check = parse(&args(&["check"]), None, false)
            .expect("ok")
            .expect("action");
        assert_eq!(run(&check, &CliOverrides::default()), 0);

        std::fs::write(&path, "{\n \"flags\": {\n  \"cpu_brand\": 1\n }\n}\n")
            .expect("write broken");
        assert_eq!(run(&check, &CliOverrides::default()), 1);

        std::fs::remove_file(&path).expect("remove fixture");
        assert_eq!(run(&check, &CliOverrides::default()), 1);
    }

    #[cfg(unix)]
    #[test]
    fn path_and_check_follow_the_config_flag() {
        let dir = crate::test_utils::TempDir::new("custom");
        let path = dir.write("custom.jsonc", "{ flags: { memory_unit: \"kib\" } }");

        let check = parse(&args(&["check"]), Some(path.to_str().unwrap()), false)
            .expect("ok")
            .expect("action");
        assert_eq!(run(&check, &CliOverrides::default()), 0);

        let missing = dir.path().join("nope.jsonc");
        let broken = parse(&args(&["check"]), Some(missing.to_str().unwrap()), false)
            .expect("ok")
            .expect("action");
        assert_eq!(run(&broken, &CliOverrides::default()), 1);
    }
}
