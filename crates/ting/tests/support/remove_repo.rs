use super::{run_held, CALL_BOUND};
use std::path::Path;
use std::process::Command;

pub fn remove_repo(path: &Path) {
    let mut command = Command::new("ccting");
    command.args(["uninit", "-f"]).arg(path);
    let uninit = match run_held(command, CALL_BOUND) {
        Ok(output) if output.status.success() => Ok(()),
        Ok(output) => Err(String::from_utf8_lossy(&output.stderr).into_owned()),
        Err(message) => Err(message),
    };
    let removed = std::fs::remove_dir_all(path);
    if uninit.is_ok() && removed.is_ok() {
        return;
    }
    let message = format!("failed to remove temporary repository: ccting uninit {uninit:?}, remove {removed:?}");
    if std::thread::panicking() {
        eprintln!("{message}");
    } else {
        panic!("{message}");
    }
}
