use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

static NEXT: AtomicUsize = AtomicUsize::new(0);

pub fn temp_path(prefix: &str) -> PathBuf {
    let nanos = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
    fs::canonicalize(std::env::temp_dir()).unwrap().join(format!(
        "{prefix}{}-{nanos}-{}", std::process::id(), NEXT.fetch_add(1, Ordering::Relaxed)
    ))
}
