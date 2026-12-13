use std::env;
use std::path::Path;
use std::time::Duration;

use crate::modules::{cmd, parsers};

const VERSION_TIMEOUT: Duration = Duration::from_millis(800);

pub fn get_shell(show_path: bool, show_version: bool) -> Option<String> {
    let shell_path = env::var("SHELL").ok()?;
    let shell_name = Path::new(&shell_path)
        .file_name()?
        .to_string_lossy()
        .to_string();

    let mut shell = if show_path {
        format!("{shell_path} ")
    } else {
        format!("{shell_name} ")
    };

    if show_version && let Some(version) = shell_version(&shell_path, &shell_name) {
        shell.push_str(&version);
    }

    Some(parsers::clean_shell_string(&shell))
}

fn shell_version(path: &str, name: &str) -> Option<String> {
    match name {
        "bash" => cmd::run(
            path,
            &["-c", "printf %s \"$BASH_VERSION\""],
            VERSION_TIMEOUT,
        )
        .map(|value| value.split('-').next().unwrap_or("").to_string()),
        "zsh" => cmd::run(path, &["--version"], VERSION_TIMEOUT).and_then(|value| {
            value
                .split_whitespace()
                .find(|part| part.chars().next().is_some_and(|c| c.is_ascii_digit()))
                .map(str::to_string)
        }),
        "nu" => cmd::run(path, &["-c", "version | get version"], VERSION_TIMEOUT)
            .map(|value| value.lines().next().unwrap_or("").trim().to_string()),
        _ => cmd::run(path, &["--version"], VERSION_TIMEOUT)
            .map(|value| value.lines().next().unwrap_or("").trim().to_string()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_utils::EnvLock;

    #[test]
    fn shell_is_none_without_env() {
        let env_lock = EnvLock::acquire(&["SHELL"]);
        env_lock.remove_var("SHELL");
        assert!(get_shell(false, false).is_none());
        drop(env_lock);
    }

    #[test]
    fn shell_name_is_reported() {
        let env_lock = EnvLock::acquire(&["SHELL"]);
        env_lock.set_var("SHELL", "/bin/zsh");
        let value = get_shell(false, false).expect("expected shell");
        assert_eq!(value, "zsh");
        drop(env_lock);
    }
}
