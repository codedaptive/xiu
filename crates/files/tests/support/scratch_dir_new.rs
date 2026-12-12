use std::fs;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use super::scratch_dir::ScratchDir;

static NEXT_DIR: AtomicU64 = AtomicU64::new(0);

impl ScratchDir {
    pub fn new() -> Self {
        let path = std::env::temp_dir().join(format!(
            "xiu-files-test-{}-{}-{}",
            std::process::id(),
            SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos(),
            NEXT_DIR.fetch_add(1, Ordering::Relaxed),
        ));
        fs::create_dir(&path).unwrap();
        Self(path)
    }
}
