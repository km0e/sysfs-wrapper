use std::path::PathBuf;
use std::sync::Mutex;
use tempfile::TempDir;

static MOCK_LOCK: Mutex<()> = Mutex::new(());

/// Build a mock sysfs tree and return the guard (which deletes it on drop).
///
/// `entries` is a list of `(relative_path, file_contents)` pairs. The relative
/// path is relative to the mock sysfs root (e.g. `"class/backlight/intel_backlight/brightness"`).
pub fn mock_sysfs(entries: &[(&str, &str)]) -> MockSysfs {
    let dir = tempfile::tempdir().expect("failed to create temp dir");
    let root = dir.path().to_path_buf();

    for (rel_path, contents) in entries {
        let full = root.join(rel_path);
        if let Some(parent) = full.parent() {
            std::fs::create_dir_all(parent).expect("failed to create mock dir");
        }
        std::fs::write(&full, contents).expect("failed to write mock file");
    }

    MockSysfs { root, _dir: dir }
}

pub struct MockSysfs {
    root: PathBuf,
    _dir: TempDir,
}

impl MockSysfs {
    /// Run a closure with `SYSFS_CLASS_ROOT` set to this mock tree.
    ///
    /// Uses a mutex to prevent parallel tests from clobbering the env var.
    pub fn run<T>(&self, f: impl FnOnce() -> T) -> T {
        let _guard = MOCK_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        unsafe {
            std::env::set_var("SYSFS_CLASS_ROOT", &self.root);
        }
        let result = f();
        unsafe {
            std::env::remove_var("SYSFS_CLASS_ROOT");
        }
        result
    }
}
