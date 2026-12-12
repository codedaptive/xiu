//! Test support: a fresh folder under the system temp folder for one test, removed when the test drops it.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

static NEXT_DIR: AtomicU64 = AtomicU64::new(0);

pub(crate) struct ScratchDir(PathBuf);

impl ScratchDir {
    pub(crate) fn new() -> Self {
        // The process id keeps parallel test binaries apart; the counter keeps this binary's tests apart.
        let path = std::env::temp_dir().join(format!(
            "xiu-files-unit-{}-{}",
            std::process::id(),
            NEXT_DIR.fetch_add(1, Ordering::Relaxed),
        ));
        fs::create_dir(&path).unwrap();
        Self(path)
    }

    pub(crate) fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for ScratchDir {
    fn drop(&mut self) {
        // Ignored: a panic here while a failed test unwinds would abort the run and hide its report.
        let _ = fs::remove_dir_all(&self.0);
    }
}
