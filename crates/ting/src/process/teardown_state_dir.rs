use super::retry_in_use::retry_in_use;
use super::teardown_with::teardown_with;
use crate::process::LiveHost;
use crate::process::locate_ccting;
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
        || {
            retry_in_use(|| std::fs::remove_dir_all(folder), in_use, std::thread::sleep)
                .map_err(|e| format!("remove_dir_all failed: {e}"))
        },
    )
}

#[cfg(windows)]
fn in_use(error: &std::io::Error) -> bool {
    matches!(error.raw_os_error(), Some(32 | 5))
}

#[cfg(not(windows))]
fn in_use(_: &std::io::Error) -> bool {
    false
}
