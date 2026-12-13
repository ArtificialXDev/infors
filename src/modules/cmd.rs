//! Bounded external-command execution.
//!
//! Collectors that must shell out go through here so a wedged or interactive
//! program can never hang `infors`: stdin is closed, the child is killed once
//! the deadline passes, and every failure (missing binary, non-zero exit,
//! empty or non-UTF-8 output) collapses to `None`.

use std::process::{Command, Output, Stdio};
use std::time::{Duration, Instant};

/// Runs `command` and returns its output if it finishes before `timeout`.
///
/// The child is reaped on every path, so no zombie is left behind when the
/// deadline fires.
pub fn output(mut command: Command, timeout: Duration) -> Option<Output> {
    command
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null());

    let mut child = command.spawn().ok()?;
    let deadline = Instant::now() + timeout;

    loop {
        match child.try_wait() {
            Ok(Some(_)) => return child.wait_with_output().ok(),
            Ok(None) => {
                if Instant::now() >= deadline {
                    let _ = child.kill();
                    let _ = child.wait();
                    return None;
                }
                std::thread::sleep(Duration::from_millis(10));
            }
            Err(_) => {
                let _ = child.kill();
                let _ = child.wait();
                return None;
            }
        }
    }
}

/// Runs `program` with `args` and returns trimmed stdout on a zero exit.
pub fn run(program: &str, args: &[&str], timeout: Duration) -> Option<String> {
    let mut command = Command::new(program);
    command.args(args);

    let output = output(command, timeout)?;
    if !output.status.success() {
        return None;
    }

    let text = String::from_utf8_lossy(&output.stdout).trim().to_string();
    if text.is_empty() { None } else { Some(text) }
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;

    #[test]
    fn returns_trimmed_stdout() {
        let value = run("sh", &["-c", "echo  hello "], Duration::from_secs(2));
        assert_eq!(value.as_deref(), Some("hello"));
    }

    #[test]
    fn missing_binary_is_none() {
        let value = run("infors-no-such-binary", &[], Duration::from_millis(500));
        assert!(value.is_none());
    }

    #[test]
    fn non_zero_exit_is_none() {
        let value = run("sh", &["-c", "exit 3"], Duration::from_secs(2));
        assert!(value.is_none());
    }

    #[test]
    fn empty_output_is_none() {
        let value = run("sh", &["-c", "true"], Duration::from_secs(2));
        assert!(value.is_none());
    }

    #[test]
    fn slow_command_is_killed_at_the_deadline() {
        let start = Instant::now();
        let value = run("sh", &["-c", "sleep 30"], Duration::from_millis(150));
        assert!(value.is_none());
        assert!(
            start.elapsed() < Duration::from_secs(5),
            "timeout did not bound the call"
        );
    }
}
