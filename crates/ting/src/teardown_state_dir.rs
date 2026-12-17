use crate::teardown_with::teardown_with;
use crate::TeardownReport;
use std::path::Path;
use std::process::Command;

pub fn teardown_state_dir(folder: &Path) -> TeardownReport {
    teardown_with(
        |name| folder.join(name).exists(),
        || {
            Command::new("ccting")
                .args(["daemon", "--stop"])
                .env("CCTING_STATE_DIR", folder)
                .output()
                .map_err(|e| format!("could not run ccting daemon --stop: {e}"))
        },
        || std::fs::remove_dir_all(folder).map_err(|e| format!("remove_dir_all failed: {e}")),
    )
}
