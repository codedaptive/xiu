// Shared cleanup for temporary ccting repositories.
use std::path::Path;
use std::process::Command;

/// Runs `ccting uninit -f` on the repository, then removes its folder. ccting's background builder can still write
/// into the repository's `.codegraph` after it answers; uninit releases it before the delete. A failure of either
/// step panics, or is printed when the test is already unwinding.
pub fn remove_repo(path: &Path) {
    let uninit = match Command::new("ccting").args(["uninit", "-f"]).arg(path).output() {
        Ok(output) if output.status.success() => Ok(()),
        Ok(output) => Err(String::from_utf8_lossy(&output.stderr).into_owned()),
        Err(e) => Err(e.to_string()),
    };
    let removed = std::fs::remove_dir_all(path);
    if uninit.is_ok() && removed.is_ok() {
        return;
    }
    let message = format!("failed to remove temporary repository: ccting uninit {uninit:?}, remove {removed:?}");
    // A second panic while the test is already unwinding would abort the run and hide the test's own failure.
    if std::thread::panicking() {
        eprintln!("{message}");
    } else {
        panic!("{message}");
    }
}
