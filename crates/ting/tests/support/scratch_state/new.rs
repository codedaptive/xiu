use super::{isolate_home, ScratchState};
#[cfg(unix)]
use std::path::PathBuf;
use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};

static LOCK: Mutex<()> = Mutex::new(());

impl ScratchState {
    pub fn new() -> Self {
        let lock = LOCK.lock().unwrap_or_else(|e| e.into_inner());
        #[cfg(unix)]
        let base = PathBuf::from("/tmp");
        #[cfg(not(unix))]
        let base = std::path::absolute(std::env::temp_dir()).unwrap();
        let path = base.join(format!(
            "ting-state-{}-{}",
            std::process::id(),
            SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos()
        ));
        std::fs::create_dir(&path).unwrap();
        std::env::set_var("CCTING_STATE_DIR", &path);
        let saved_env = isolate_home(&path.join("home"));
        Self { path, saved_env, torn_down: false, _lock: lock }
    }
}
