use super::{run_held::run_held, CALL_BOUND};
use std::path::Path;
use std::process::Command;

pub fn remove_repo(path: &Path) {
    let uninit = match run_held(Command::new("ccting").args(["uninit", "-f"]).arg(path)) {
        Ok(Some(output)) if output.status.success() => Ok(()),
        Ok(Some(output)) => Err(String::from_utf8_lossy(&output.stderr).into_owned()),
        Ok(None) => Err(format!("ccting uninit did not answer within {} s; killed it", CALL_BOUND.as_secs())),
        Err(e) => Err(e.to_string()),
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
