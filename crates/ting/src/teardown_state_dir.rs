use super::teardown_with::teardown_with;
use crate::live_host::LiveHost;
use crate::locate_ccting::locate_ccting;
use crate::TeardownReport;
use std::path::Path;
use std::process::Command;

pub fn teardown_state_dir(folder: &Path) -> TeardownReport {
    teardown_with(
        |name| folder.join(name).exists(),
        || {
            let ccting = locate_ccting(&LiveHost)
                .ok_or_else(|| "could not run ccting daemon --stop: ccting is not on PATH".to_string())?;
            Command::new(ccting)
                .args(["daemon", "--stop"])
                .env("CCTING_STATE_DIR", folder)
                .output()
                .map_err(|e| format!("could not run ccting daemon --stop: {e}"))
        },
        || std::fs::remove_dir_all(folder).map_err(|e| format!("remove_dir_all failed: {e}")),
    )
}
