//! Shell completion scripts, all generated from [`crate::cli::OPTIONS`].
//!
//! Every generator completes the flags, the `config` and `cache` actions and,
//! after `--modules`, `--only`, `--hide`, `--theme` and `--completions`, the
//! module names, theme names and supported shells from the same tables the
//! binary uses.

use super::{CliOption, Surface, lookup, names, surface_names};
use crate::cache::cli::{ACTIONS as CACHE_ACTIONS, subcommand_names as cache_subcommands};
use crate::config::cli::{ACTIONS, subcommand_names};

/// Shells `--completions` understands, in documentation order.
pub const SHELLS: &[&str] = &["bash", "zsh", "fish", "powershell", "nushell", "elvish"];

/// How the `config` keyword is described wherever it is offered.
const CONFIG_SUMMARY: &str = "Manage config.jsonc";

/// How the `cache` keyword is described wherever it is offered.
const CACHE_SUMMARY: &str = "Inspect and clear the collector cache";

/// Options every `infors config <action>` accepts.
const CONFIG_SHARED: &[&str] = &["--config", "--no-config"];

/// Global options every `infors cache <action>` accepts.
const CACHE_SHARED: &[&str] = &["--config", "--no-config", "--cache-dir"];

/// Options that only apply to one `config` action.
const CONFIG_ACTION_OPTIONS: &[&str] = &["--shell", "--force"];

/// Column the nushell generator aligns its `# comments` at.
const NU_COMMENT_COLUMN: usize = 40;

/// Whether `shell` has a completion script, ignoring case and the `pwsh` alias.
pub fn is_supported(shell: &str) -> bool {
    matches!(
        shell.to_ascii_lowercase().as_str(),
        "bash" | "zsh" | "fish" | "powershell" | "pwsh" | "nushell" | "elvish"
    )
}

/// Renders completions for `shell`, or a usage message for unknown shells.
pub fn render(shell: &str) -> String {
    match shell.to_ascii_lowercase().as_str() {
        "bash" => bash(),
        "zsh" => zsh(),
        "fish" => fish(),
        "powershell" | "pwsh" => powershell(),
        "nushell" => nushell(),
        "elvish" => elvish(),
        other => unsupported(other),
    }
}

fn unsupported(shell: &str) -> String {
    format!(
        "❌ Unsupported shell: {shell}\n⚠️ Supported shells: {}\n",
        SHELLS.join(", ")
    )
}

/// Root flags, then the `config` keyword, its actions and its own options.
fn flat_words() -> String {
    let mut words = surface_names(Surface::Root);
    words.push("config".to_string());
    words.extend(subcommand_names().into_iter().map(str::to_string));
    words.extend(surface_names(Surface::Config));
    words.push("cache".to_string());
    words.extend(cache_subcommands().into_iter().map(str::to_string));
    words.extend(surface_names(Surface::Cache));
    words.join(" ")
}

fn bash() -> String {
    let mut out = String::from(concat!(
        "# bash completion for infors\n",
        "_infors_complete() {\n",
        "    local cur prev modules themes shells\n",
        "    cur=\"${COMP_WORDS[COMP_CWORD]}\"\n",
        "    prev=\"\"\n",
        "    if (( COMP_CWORD > 0 )); then\n",
        "        prev=\"${COMP_WORDS[COMP_CWORD-1]}\"\n",
        "    fi\n\n",
    ));
    out.push_str(&format!("    modules='{}'\n", module_names().join(" ")));
    out.push_str(&format!("    themes='{}'\n", theme_names().join(" ")));
    out.push_str(&format!("    shells='{}'\n\n", shell_names().join(" ")));
    out.push_str(concat!(
        "    case \"$prev\" in\n",
        "        --modules|--only|--hide)\n",
        "            COMPREPLY=($(compgen -W \"$modules\" -- \"$cur\"))\n",
        "            return 0\n",
        "            ;;\n",
        "        --theme)\n",
        "            COMPREPLY=($(compgen -W \"$themes\" -- \"$cur\"))\n",
        "            return 0\n",
        "            ;;\n",
        "        --completions)\n",
        "            COMPREPLY=($(compgen -W \"$shells\" -- \"$cur\"))\n",
        "            return 0\n",
        "            ;;\n",
        "    esac\n\n",
        "    case \"$cur\" in\n",
        "        --modules=*|--only=*|--hide=*)\n",
        "            COMPREPLY=($(compgen -W \"$modules\" -P \"${cur%%=*}=\" -- \"${cur#*=}\"))\n",
        "            return 0\n",
        "            ;;\n",
        "        --theme=*)\n",
        "            COMPREPLY=($(compgen -W \"$themes\" -P '--theme=' -- \"${cur#*=}\"))\n",
        "            return 0\n",
        "            ;;\n",
        "        --completions=*)\n",
        "            COMPREPLY=($(compgen -W \"$shells\" -P '--completions=' -- \"${cur#*=}\"))\n",
        "            return 0\n",
        "            ;;\n",
        "    esac\n\n",
    ));
    out.push_str(&format!(
        "    COMPREPLY=($(compgen -W '{}' -- \"$cur\"))\n",
        flat_words()
    ));
    out.push_str("}\ncomplete -F _infors_complete infors\n");
    out
}

fn zsh() -> String {
    let mut out = String::from("#compdef infors\n_infors() {\n    local modules themes shells\n");
    out.push_str(&format!("    modules=({})\n", module_names().join(" ")));
    out.push_str(&format!("    themes=({})\n", theme_names().join(" ")));
    out.push_str(&format!(
        "    shells=({})\n\n    _arguments -s \\\n",
        shell_names().join(" ")
    ));
    for (flag, label, values) in [
        ("--modules", "modules", "$modules"),
        ("--only", "modules", "$modules"),
        ("--hide", "modules", "$modules"),
        ("--theme", "theme", "$themes"),
        ("--completions", "shell", "$shells"),
    ] {
        let summary = lookup(flag).expect("value flag resolves").summary;
        out.push_str(&format!(
            "        '{flag}[{summary}]:{label}:({values})' \\\n"
        ));
    }
    out.push_str(&format!("        '*: :({})'\n", flat_words()));
    out.push_str(concat!(
        "}\n",
        "if [[ \"${funcstack[1]}\" == \"_infors\" ]]; then\n",
        "    _infors \"$@\"\n",
        "else\n",
        "    compdef _infors infors 2>/dev/null\n",
        "fi\n",
    ));
    out
}

fn fish() -> String {
    let mut out = String::new();

    for option in super::OPTIONS
        .iter()
        .filter(|option| option.surface == Surface::Root)
    {
        for name in names(option) {
            let values = (name == option.long).then(|| match option.long {
                "--modules" | "--only" | "--hide" => module_names(),
                "--theme" => theme_names(),
                "--completions" => shell_names(),
                _ => Vec::new(),
            });
            match values.as_deref() {
                Some(values) if !values.is_empty() => out.push_str(&format!(
                    "complete -c infors -l {} -r -f -a \"{}\" -d \"{}\"\n",
                    &name[2..],
                    values.join(" "),
                    fish_description(option.summary)
                )),
                _ => out.push_str(&format!("complete -c infors -l {}\n", &name[2..])),
            }
        }
    }

    out.push_str(&format!(
        "complete -c infors -n \"__fish_use_subcommand\" -a config -d \"{}\"\n",
        fish_description(CONFIG_SUMMARY)
    ));

    for action in ACTIONS {
        out.push_str(&format!(
            "complete -c infors -n \"__fish_seen_subcommand_from config\" -a {} -d \"{}\"\n",
            action.name,
            fish_description(action.summary)
        ));
    }

    for action in ACTIONS {
        out.push_str(&format!(
            "complete -c infors -n \"__fish_seen_subcommand_from {}\" -l config -r -d \"Config file to use\"\n",
            action.name
        ));
    }

    for action in ACTIONS {
        for name in action.options {
            let option = lookup(name).expect("the action table only names known options");
            let short = option
                .short
                .map(|short| format!(" -s {short}"))
                .unwrap_or_default();
            out.push_str(&format!(
                "complete -c infors -n \"__fish_seen_subcommand_from {}\" -l {}{short} -d \"{}\"\n",
                action.name,
                &option.long[2..],
                fish_description(option.summary)
            ));
        }
    }

    for option in super::OPTIONS
        .iter()
        .filter(|option| option.surface == Surface::Cache)
    {
        for name in names(option) {
            out.push_str(&format!("complete -c infors -l {}\n", &name[2..]));
        }
    }

    out.push_str(&format!(
        "complete -c infors -n \"__fish_use_subcommand\" -a cache -d \"{}\"\n",
        fish_description(CACHE_SUMMARY)
    ));

    for action in CACHE_ACTIONS {
        out.push_str(&format!(
            "complete -c infors -n \"__fish_seen_subcommand_from cache\" -a {} -d \"{}\"\n",
            action.name,
            fish_description(action.summary)
        ));
    }

    for action in CACHE_ACTIONS {
        for name in action.options {
            let option = lookup(name).expect("the action table only names known options");
            let short = option
                .short
                .map(|short| format!(" -s {short}"))
                .unwrap_or_default();
            out.push_str(&format!(
                "complete -c infors -n \"__fish_seen_subcommand_from {}\" -l {}{short} -d \"{}\"\n",
                action.name,
                &option.long[2..],
                fish_description(option.summary)
            ));
        }
    }

    out
}

/// Module names offered after `--modules`, `--only` and `--hide`.
fn module_names() -> Vec<String> {
    crate::core::module_names()
        .into_iter()
        .map(str::to_string)
        .collect()
}

/// Theme names offered after `--theme`.
fn theme_names() -> Vec<String> {
    crate::modules::theme::names()
        .into_iter()
        .map(str::to_string)
        .collect()
}

fn shell_names() -> Vec<String> {
    SHELLS.iter().map(|shell| shell.to_string()).collect()
}

fn config_option_names() -> Vec<String> {
    CONFIG_SHARED
        .iter()
        .chain(CONFIG_ACTION_OPTIONS.iter())
        .map(|name| name.to_string())
        .collect()
}

fn cache_option_names() -> Vec<String> {
    let mut names: Vec<String> = CACHE_SHARED
        .iter()
        .map(|name| (*name).to_string())
        .collect();
    names.extend(surface_names(Surface::Cache));
    names
}

/// Powershell single-quoted literal; a doubled quote is the only escape.
fn ps(value: &str) -> String {
    format!("'{}'", value.replace('\'', "''"))
}

/// Nushell and elvish single-quoted literal, where a doubled quote is literal.
fn quoted(value: &str) -> String {
    format!("'{}'", value.replace('\'', "''"))
}

/// Fish expands `$` and `\\` inside double quotes when the script is sourced,
/// so a description has to escape both to stay literal.
fn fish_description(value: &str) -> String {
    value
        .replace('\\', "\\\\")
        .replace('"', "\\\"")
        .replace('$', "\\$")
}

/// Collapses a description onto one line, so it cannot break a comment.
fn one_line(value: &str) -> String {
    value.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn powershell() -> String {
    let mut out = String::from(concat!(
        "# powershell completion for infors\n",
        "Register-ArgumentCompleter -Native -CommandName 'infors' -ScriptBlock {\n",
        "    param($wordToComplete, $commandAst, $cursorPosition)\n\n",
    ));

    let mut described: Vec<String> = Vec::new();
    let mut push_description = |out: &mut String, name: &str, summary: &str| {
        let summary = one_line(summary);
        if summary.is_empty() || described.iter().any(|seen| seen == name) {
            return;
        }
        described.push(name.to_string());
        out.push_str(&format!("        {} = {}\n", ps(name), ps(&summary)));
    };

    out.push_str("    $descriptions = @{\n");
    for name in surface_names(Surface::Root) {
        let option = lookup(&name).expect("root names resolve");
        push_description(&mut out, &name, option.summary);
    }
    push_description(&mut out, "config", CONFIG_SUMMARY);
    for action in ACTIONS {
        push_description(&mut out, action.name, action.summary);
    }
    for name in config_option_names() {
        let option = lookup(&name).expect("config names resolve");
        push_description(&mut out, &name, option.summary);
    }
    push_description(&mut out, "cache", CACHE_SUMMARY);
    for action in CACHE_ACTIONS {
        push_description(&mut out, action.name, action.summary);
    }
    for name in cache_option_names() {
        let option = lookup(&name).expect("cache names resolve");
        push_description(&mut out, &name, option.summary);
    }
    out.push_str("    }\n\n");

    out.push_str(&ps_array("moduleNames", &module_names()));
    out.push_str(&ps_array("themeNames", &theme_names()));
    out.push_str(&ps_array("shellNames", &shell_names()));
    out.push_str(&ps_array("configActions", &subcommand_names()));
    out.push_str(&ps_array("configOptions", &config_option_names()));
    out.push_str(&ps_array("cacheActions", &cache_subcommands()));
    out.push_str(&ps_array("cacheOptions", &cache_option_names()));

    let mut roots = surface_names(Surface::Root);
    roots.push("config".to_string());
    roots.push("cache".to_string());
    out.push_str(&ps_array("rootCandidates", &roots));

    out.push_str(concat!(
        "\n    $words = @($commandAst.CommandElements | ForEach-Object { $_.ToString() })\n",
        "    $previous = ''\n",
        "    if ($words.Count -ge 1) { $previous = $words[-1] }\n",
        "    if ($previous -eq $wordToComplete -and $words.Count -ge 2) { $previous = $words[-2] }\n\n",
        "    $candidates = switch ($previous) {\n",
        "        { $_ -in '--modules', '--only', '--hide' } { $moduleNames; break }\n",
        "        '--theme' { $themeNames; break }\n",
        "        '--completions' { $shellNames; break }\n",
        "        'config' { $configActions; break }\n",
        "        'cache' { $cacheActions; break }\n",
        "        default {\n",
        "            if ($words -contains 'config') { $configOptions }\n",
        "            elseif ($words -contains 'cache') { $cacheOptions }\n",
        "            else { $rootCandidates }\n",
        "        }\n",
        "    }\n\n",
        "    foreach ($candidate in $candidates) {\n",
        "        if ($candidate -like \"$wordToComplete*\") {\n",
        "            $toolTip = $descriptions[$candidate]\n",
        "            if ($null -eq $toolTip) { $toolTip = $candidate }\n",
        "            [System.Management.Automation.CompletionResult]::new($candidate, $candidate, 'ParameterName', $toolTip)\n",
        "        }\n",
        "    }\n",
        "}\n",
    ));

    out
}

fn ps_array(name: &str, values: &[impl AsRef<str>]) -> String {
    let mut out = format!("    ${name} = @(");
    for (index, value) in values.iter().enumerate() {
        if index > 0 {
            out.push_str(", ");
        }
        out.push_str(&ps(value.as_ref()));
    }
    out.push_str(")\n");
    out
}

fn nushell() -> String {
    let mut out = String::from("# nushell completion for infors\nmodule completions {\n");

    out.push_str(&nu_completer("commands", &["config", "cache"]));
    out.push_str(&nu_completer("actions", &subcommand_names()));
    out.push_str(&nu_completer("cache-actions", &cache_subcommands()));
    out.push_str(&nu_completer("modules", &module_names()));
    out.push_str(&nu_completer("themes", &theme_names()));
    out.push_str(&nu_completer("shells", &shell_names()));
    out.push('\n');

    out.push_str("    export extern infors [\n");
    for option in super::OPTIONS
        .iter()
        .filter(|option| option.surface == Surface::Root)
    {
        out.push_str(&nu_flag_lines(option));
    }
    out.push_str(&nu_line(
        "command?: string@\"nu-complete infors commands\"",
        CONFIG_SUMMARY,
    ));
    out.push_str("    ]\n");

    out.push_str("\n    export extern \"infors config\" [\n");
    out.push_str(&nu_line(
        "action?: string@\"nu-complete infors actions\"",
        "Print, validate, edit or show the config",
    ));
    for name in CONFIG_SHARED {
        out.push_str(&nu_flag_lines(lookup(name).expect("config names resolve")));
    }
    out.push_str("    ]\n");

    for action in ACTIONS {
        out.push_str(&format!(
            "\n    export extern \"infors config {}\" [\n",
            action.name
        ));
        for name in CONFIG_SHARED {
            out.push_str(&nu_flag_lines(lookup(name).expect("config names resolve")));
        }
        for name in action.options {
            out.push_str(&nu_flag_lines(
                lookup(name).expect("action options resolve"),
            ));
        }
        out.push_str("    ]\n");
    }

    out.push_str("\n    export extern \"infors cache\" [\n");
    out.push_str(&nu_line(
        "action?: string@\"nu-complete infors cache-actions\"",
        CACHE_SUMMARY,
    ));
    for name in CACHE_SHARED {
        out.push_str(&nu_flag_lines(lookup(name).expect("cache names resolve")));
    }
    out.push_str("    ]\n");

    for action in CACHE_ACTIONS {
        out.push_str(&format!(
            "\n    export extern \"infors cache {}\" [\n",
            action.name
        ));
        for name in CACHE_SHARED {
            out.push_str(&nu_flag_lines(lookup(name).expect("cache names resolve")));
        }
        for name in action.options {
            out.push_str(&nu_flag_lines(
                lookup(name).expect("action options resolve"),
            ));
        }
        out.push_str("    ]\n");
    }

    out.push_str("}\nexport use completions *\n");
    out
}

fn nu_completer(name: &str, values: &[impl AsRef<str>]) -> String {
    let list = values
        .iter()
        .map(|value| quoted(&one_line(value.as_ref())))
        .collect::<Vec<_>>()
        .join(" ");
    format!("    def \"nu-complete infors {name}\" [] {{ [ {list} ] }}\n")
}

/// One subcommand or flag row, with its `#` comment aligned.
fn nu_line(spec: &str, summary: &str) -> String {
    let text = one_line(summary);
    if text.is_empty() {
        return format!("        {spec}\n");
    }
    let padding = NU_COMMENT_COLUMN.saturating_sub(spec.chars().count() + 8);
    format!("        {spec}{}# {text}\n", " ".repeat(padding.max(1)))
}

/// Every spelling of `option`, one row each, for a nushell `extern` block.
fn nu_flag_lines(option: &'static CliOption) -> String {
    let mut out = String::new();

    for name in names(option) {
        let mut spec = name.clone();
        if name == option.long {
            if let Some(short) = option.short {
                spec.push_str(&format!("(-{short})"));
            }
            if option.value.is_some() {
                spec.push_str(": string");
                spec.push_str(match option.long {
                    "--modules" | "--only" | "--hide" => "@\"nu-complete infors modules\"",
                    "--theme" => "@\"nu-complete infors themes\"",
                    "--completions" => "@\"nu-complete infors shells\"",
                    _ => "",
                });
            }
        }
        out.push_str(&nu_line(&spec, option.summary));
    }

    out
}

fn elvish() -> String {
    let mut out = String::from("# elvish completion for infors\n");

    let mut options = surface_names(Surface::Root);
    options.push("config".to_string());
    options.extend(subcommand_names().into_iter().map(str::to_string));
    options.extend(surface_names(Surface::Config));
    options.push("cache".to_string());
    options.extend(cache_subcommands().into_iter().map(str::to_string));
    options.extend(surface_names(Surface::Cache));

    out.push_str(&elvish_list("infors-options", &options));
    out.push_str(&elvish_list("infors-modules", &module_names()));
    out.push_str(&elvish_list("infors-themes", &theme_names()));
    out.push_str(&elvish_list("infors-shells", &shell_names()));
    out.push_str(&elvish_list("infors-actions", &subcommand_names()));
    out.push_str(&elvish_list("infors-cache-actions", &cache_subcommands()));
    out.push_str(&elvish_list(
        "infors-config-options",
        &config_option_names(),
    ));
    out.push_str(&elvish_list("infors-cache-options", &cache_option_names()));

    out.push_str(&elvish_list(
        "infors-value-flags",
        &["--modules", "--only", "--hide"],
    ));
    out.push_str(concat!(
        "\nset edit:completion:arg-completer[infors] = {|@words|\n",
        "    use str\n",
        "    var last = $words[-1]\n",
        "    var previous = ''\n",
        "    if (> (count $words) 1) { set previous = $words[-2] }\n\n",
        "    var candidates = $infors-options\n",
        "    if (has-value $infors-value-flags $previous) {\n",
        "        set candidates = $infors-modules\n",
        "    } elif (eq $previous '--theme') {\n",
        "        set candidates = $infors-themes\n",
        "    } elif (eq $previous '--completions') {\n",
        "        set candidates = $infors-shells\n",
        "    } elif (eq $previous 'config') {\n",
        "        set candidates = $infors-actions\n",
        "    } elif (has-value $words 'config') {\n",
        "        set candidates = $infors-config-options\n",
        "    }\n\n",
        "    each {|candidate| if (str:has-prefix $candidate $last) { put $candidate } } $candidates\n",
        "}\n",
    ));

    out
}

fn elvish_list(name: &str, values: &[impl AsRef<str>]) -> String {
    let mut out = format!("var {name} = [");
    for (index, value) in values.iter().enumerate() {
        if index > 0 {
            out.push(' ');
        }
        out.push_str(&quoted(&one_line(value.as_ref())));
    }
    out.push_str("]\n");
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cli::{OPTIONS, all_flag_names};

    fn golden(name: &str) -> &'static str {
        match name {
            "bash" => include_str!("golden/bash.txt"),
            "zsh" => include_str!("golden/zsh.txt"),
            "fish" => include_str!("golden/fish.txt"),
            "powershell" => include_str!("golden/powershell.ps1"),
            "nushell" => include_str!("golden/nushell.nu"),
            "elvish" => include_str!("golden/elvish.elv"),
            other => panic!("no golden file for {other}"),
        }
    }

    /// Golden files are text: a CRLF checkout must not count as a regression.
    fn normalize(text: &str) -> String {
        text.replace("\r\n", "\n")
    }

    /// The module list is platform-dependent (`wsl` is Linux-only), so the
    /// golden comparison keeps its line but ignores its contents; the module
    /// names themselves are covered by `rich_shells_offer_module_theme_and_shell_names`.
    fn is_module_list(line: &str) -> bool {
        line.contains("$moduleNames = @(")
            || line.contains("def \"nu-complete infors modules\"")
            || line.contains("var infors-modules = [")
            || line.contains("modules='")
            || line.contains("modules=(")
            || line.contains("-l modules ")
            || line.contains("-l only ")
            || line.contains("-l hide ")
    }

    fn mask_module_list(script: &str) -> String {
        script
            .lines()
            .map(|line| {
                if is_module_list(line) {
                    "<module list>"
                } else {
                    line
                }
            })
            .collect::<Vec<_>>()
            .join("\n")
    }

    fn stable(script: &str) -> String {
        mask_module_list(&normalize(script))
    }

    #[test]
    fn every_shell_matches_its_golden_file() {
        for shell in SHELLS {
            assert_eq!(
                stable(&render(shell)),
                stable(golden(shell)),
                "{shell} completions drifted from their golden file"
            );
        }
    }

    #[test]
    fn the_golden_comparison_ignores_the_platform_module_list() {
        let first_module = crate::core::module_names()[0];
        for shell in SHELLS {
            let script = render(shell);
            let renamed = script
                .lines()
                .map(|line| {
                    if is_module_list(line) {
                        line.replace(first_module, &format!("{first_module}_not_a_module"))
                    } else {
                        line.to_string()
                    }
                })
                .collect::<Vec<_>>()
                .join("\n");
            assert_ne!(script, renamed, "{shell} should list {first_module}");
            assert_eq!(
                stable(&script),
                stable(&renamed),
                "{shell} golden check must ignore the module list"
            );
        }
    }

    #[test]
    fn every_shell_offers_every_flag() {
        for shell in SHELLS {
            let script = render(shell);
            for flag in all_flag_names() {
                let present = if *shell == "fish" {
                    script.contains(&format!("-l {}", flag.trim_start_matches('-')))
                } else {
                    script.contains(&flag)
                };
                assert!(present, "{shell} completions miss {flag}");
            }
        }
    }

    #[test]
    fn documented_options_carry_a_summary_and_value_placeholder() {
        for option in OPTIONS {
            assert!(!option.long.is_empty());
            if option.surface == Surface::Root && !option.hidden {
                assert!(
                    option.toggle || !option.summary.is_empty(),
                    "{} is listed in --help without a summary",
                    option.long
                );
            }
            if option.aliases.iter().any(|alias| !alias.starts_with("--")) {
                panic!("{} has a malformed alias", option.long);
            }
            if let Some(value) = option.value {
                assert!(
                    value.starts_with('<') && value.ends_with('>'),
                    "{} has a malformed value placeholder {value}",
                    option.long
                );
            }
            assert!(!option.toggle || option.value.is_none());
        }
    }

    #[test]
    fn every_shell_offers_every_config_action() {
        for shell in SHELLS {
            let script = render(shell);
            if matches!(*shell, "fish" | "powershell" | "nushell") {
                assert!(
                    script.contains(CONFIG_SUMMARY),
                    "{shell} misses the config description"
                );
            }
            for action in subcommand_names() {
                assert!(
                    script.contains(action),
                    "{shell} completions miss the `config {action}` action"
                );
            }
        }
    }

    #[test]
    fn rich_shells_offer_module_theme_and_shell_names() {
        for shell in SHELLS {
            let script = render(shell);
            for module in crate::core::module_names() {
                assert!(script.contains(module), "{shell} misses module {module}");
            }
            for theme in crate::modules::theme::names() {
                assert!(script.contains(theme), "{shell} misses theme {theme}");
            }
            for name in SHELLS {
                assert!(
                    script.contains(name),
                    "{shell} misses the {name} shell name"
                );
            }
        }
    }

    #[test]
    fn the_completions_help_text_lists_every_supported_shell() {
        let option = lookup("--completions").expect("--completions is documented");
        for shell in SHELLS {
            assert!(
                option.summary.contains(shell),
                "--completions help omits {shell}"
            );
        }
    }

    #[test]
    fn no_script_leaves_a_placeholder_behind() {
        for shell in SHELLS {
            let script = render(shell);
            for marker in ["TODO", "{name}", "{}", "<shell>", "$__"] {
                assert!(!script.contains(marker), "{shell} contains {marker}");
            }
            for line in script.lines() {
                assert_eq!(
                    line.trim_end(),
                    line,
                    "{shell} emitted trailing whitespace: {line:?}"
                );
            }
        }
    }

    #[test]
    fn shell_quoting_survives_hostile_values() {
        let hostile = "it's a \"trap\"; rm -rf / # end";
        assert_eq!(ps(hostile), "'it''s a \"trap\"; rm -rf / # end'");
        assert_eq!(quoted(hostile), "'it''s a \"trap\"; rm -rf / # end'");
        assert_eq!(one_line("two\nlines\tand  spaces"), "two lines and spaces");
        assert_eq!(one_line(""), "");
    }

    #[test]
    fn pwsh_is_accepted_as_an_alias_for_powershell() {
        assert_eq!(render("pwsh"), render("powershell"));
        assert_eq!(render("PowerShell"), render("powershell"));
    }

    #[test]
    fn fish_descriptions_escape_dollar_signs() {
        let script = render("fish");
        for line in script.lines().filter(|line| line.contains(" -d \"")) {
            let description = line.split_once(" -d \"").expect("marker present").1;
            let mut escaped = false;
            for ch in description.chars() {
                if ch == '$' {
                    assert!(
                        escaped,
                        "fish would expand this description at source time: {line}"
                    );
                }
                escaped = ch == '\\' && !escaped;
                if ch != '\\' {
                    escaped = false;
                }
            }
        }
        assert!(
            script.contains("\\$VISUAL"),
            "the editor placeholder must be escaped"
        );
    }

    #[test]
    fn fish_keeps_the_editor_placeholders_literal() {
        let probe = std::process::Command::new("fish")
            .arg("-c")
            .arg("exit 0")
            .status();
        match probe {
            Ok(status) if status.success() => {}
            _ => {
                eprintln!("skipping: fish is not installed");
                return;
            }
        }

        let dir = std::env::temp_dir().join(format!("infors-fish-{}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("temp dir");
        let script = dir.join("infors.fish");
        std::fs::write(&script, render("fish")).expect("write completion script");

        let output = std::process::Command::new("fish")
            .arg("-c")
            .arg(format!("source '{}'; complete -c infors", script.display()))
            .env("VISUAL", "/nonexistent/visual-marker")
            .env("EDITOR", "/nonexistent/editor-marker")
            .output()
            .expect("run fish");
        let _ = std::fs::remove_dir_all(&dir);

        let listing = String::from_utf8_lossy(&output.stdout);
        assert!(
            listing.contains("Open the config in $VISUAL/$EDITOR"),
            "the description is not literal: {listing}"
        );
        assert!(
            !listing.contains("/nonexistent/"),
            "fish expanded the editor variables: {listing}"
        );
    }

    #[test]
    fn cache_actions_offer_their_documented_global_options() {
        let powershell = render("powershell");
        assert!(
            powershell.contains(
                "$cacheOptions = @('--config', '--no-config', '--cache-dir', '--collector', '--all', '--yes')"
            ),
            "powershell cache completions miss a documented global option"
        );
        let nushell = render("nushell");
        for action in crate::cache::cli::subcommand_names() {
            let block = nushell
                .split(&format!("export extern \"infors cache {action}\""))
                .nth(1)
                .unwrap_or_default()
                .split(']')
                .next()
                .unwrap_or_default();
            for flag in ["--config", "--no-config", "--cache-dir"] {
                assert!(
                    block.contains(flag),
                    "nushell `cache {action}` extern misses {flag}:\n{block}"
                );
            }
        }
    }

    #[test]
    fn unknown_shells_get_a_usage_message_instead_of_a_script() {
        let message = render("tcsh");
        assert!(message.starts_with("❌ Unsupported shell: tcsh"));
        for shell in SHELLS {
            assert!(message.contains(shell), "usage list misses {shell}");
        }
        assert!(render("POWERSHELL").contains("Register-ArgumentCompleter"));
    }
}
