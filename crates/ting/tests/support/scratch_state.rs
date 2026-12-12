use std::path::PathBuf;
use std::process::Command;
use std::sync::{Mutex, MutexGuard};
use std::time::{SystemTime, UNIX_EPOCH};

static LOCK: Mutex<()> = Mutex::new(());

pub struct ScratchState {
    path: PathBuf,
    _lock: MutexGuard<'static, ()>,
}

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
        Self { path, _lock: lock }
    }
}

impl Drop for ScratchState {
    fn drop(&mut self) {
        let mut problems = Vec::new();
        if self.path.join("server.pid").exists() {
            match Command::new("ccting")
                .args(["daemon", "--stop"])
                .env("CCTING_STATE_DIR", &self.path)
                .output()
            {
                Ok(output) if output.status.success() => (),
                Ok(output) => problems.push(format!(
                    "ccting daemon --stop exited with {}: {}",
                    output.status, String::from_utf8_lossy(&output.stderr)
                )),
                Err(e) => problems.push(format!("could not run ccting daemon --stop: {e}")),
            }
        }
        for pid in ["server.pid", "builder.pid"] {
            if self.path.join(pid).exists() {
                problems.push(format!("{pid} still exists"));
            }
        }
        std::env::remove_var("CCTING_STATE_DIR");
        if let Err(e) = std::fs::remove_dir_all(&self.path) {
            problems.push(format!("remove_dir_all failed: {e}"));
        }
        if problems.is_empty() {
            return;
        }
        let message = format!("failed to clean up {}: {}", self.path.display(), problems.join("; "));
        if std::thread::panicking() {
            eprintln!("{message}");
        } else {
            panic!("{message}");
        }
    }
}
