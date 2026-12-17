use super::{ScratchState, MARKERS};
use std::process::{Command, Output};

impl ScratchState {
    pub fn stop(&self) -> Option<Result<Output, String>> {
        MARKERS.iter().any(|name| self.path.join(name).exists()).then(|| {
            Command::new("ccting")
                .args(["daemon", "--stop"])
                .env("CCTING_STATE_DIR", &self.path)
                .output()
                .map_err(|e| format!("could not run ccting daemon --stop: {e}"))
        })
    }
}
