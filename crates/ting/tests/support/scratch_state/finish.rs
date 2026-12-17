use super::{ScratchState, TeardownReport, MARKERS};
use std::process::Output;

impl ScratchState {
    pub fn finish(&mut self, stop: Option<Result<Output, String>>) -> TeardownReport {
        self.torn_down = true;
        std::env::remove_var("CCTING_STATE_DIR");
        let remaining: Vec<_> = MARKERS
            .into_iter()
            .filter(|name| self.path.join(name).exists())
            .collect();
        let removed = if remaining.is_empty() {
            std::fs::remove_dir_all(&self.path).map_err(|e| format!("remove_dir_all failed: {e}"))
        } else {
            Ok(())
        };
        TeardownReport { stop, remaining, removed }
    }
}
