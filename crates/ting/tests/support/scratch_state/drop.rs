use super::ScratchState;
use std::process::Command;

impl Drop for ScratchState {
    fn drop(&mut self) {
        let mut problems = Vec::new();
        let markers = ["server.pid", "builder.pid"];
        if markers.iter().any(|name| self.path.join(name).exists()) {
            match Command::new("ccting")
                .args(["daemon", "--stop"])
                .env("CCTING_STATE_DIR", &self.path)
                .output()
            {
                Ok(output) if output.status.success() => (),
                Ok(output) => problems.push(format!(
                    "ccting daemon --stop exited with {}: {}",
                    output.status,
                    String::from_utf8_lossy(&output.stderr)
                )),
                Err(e) => problems.push(format!("could not run ccting daemon --stop: {e}")),
            }
        }
        let remaining: Vec<_> = markers
            .into_iter()
            .filter(|name| self.path.join(name).exists())
            .collect();
        std::env::remove_var("CCTING_STATE_DIR");
        if !remaining.is_empty() {
            problems.push(format!("markers still present: {}; folder kept", remaining.join(", ")));
        } else if let Err(e) = std::fs::remove_dir_all(&self.path) {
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
