#![cfg(test)]

use once_cell::sync::Lazy;
use std::env;
use std::ffi::OsString;
#[cfg(unix)]
use std::path::Path;
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Mutex, MutexGuard};

static ENV_GUARD: Lazy<Mutex<()>> = Lazy::new(|| Mutex::new(()));

pub(crate) struct EnvLock {
    saved: Vec<(OsString, Option<OsString>)>,
    _guard: MutexGuard<'static, ()>,
}

impl EnvLock {
    pub(crate) fn acquire(vars: &[&str]) -> Self {
        // A test that panics while holding the guard must not poison the
        // environment for every later test in the same process.
        let guard = ENV_GUARD.lock().unwrap_or_else(|err| err.into_inner());
        let saved = vars
            .iter()
            .map(|key| (OsString::from(key), env::var_os(key)))
            .collect();
        Self {
            saved,
            _guard: guard,
        }
    }

    pub(crate) fn set_var(&self, key: &str, value: &str) {
        unsafe { env::set_var(key, value) };
    }

    pub(crate) fn remove_var(&self, key: &str) {
        unsafe { env::remove_var(key) };
    }
}

impl Drop for EnvLock {
    fn drop(&mut self) {
        for (key, value) in &self.saved {
            unsafe {
                if let Some(val) = value {
                    env::set_var(key, val);
                } else {
                    env::remove_var(key);
                }
            }
        }
    }
}

/// A throwaway directory for tests that need real files.
pub(crate) struct TempDir {
    path: PathBuf,
}

impl TempDir {
    /// Creates a uniquely named directory under the OS temp directory.
    pub(crate) fn new(label: &str) -> Self {
        static COUNTER: AtomicUsize = AtomicUsize::new(0);
        let unique = COUNTER.fetch_add(1, Ordering::Relaxed);
        let path = env::temp_dir().join(format!(
            "infors-test-{label}-{}-{unique}",
            std::process::id()
        ));
        std::fs::create_dir_all(&path).expect("create temp dir");
        Self { path }
    }

    /// The directory on disk. Only the Unix-only config tests ask for it.
    #[cfg(unix)]
    pub(crate) fn path(&self) -> &Path {
        &self.path
    }

    /// Writes `contents` to `name` inside the directory and returns its path.
    pub(crate) fn write(&self, name: &str, contents: &str) -> PathBuf {
        let path = self.path.join(name);
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).expect("create parent dir");
        }
        std::fs::write(&path, contents).expect("write fixture");
        path
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.path);
    }
}
