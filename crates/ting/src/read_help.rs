// Runs `ccting --help` with no input and its errors discarded, keeping the listing a part is read from.
use crate::probe_args::probe_args;
use std::path::Path;
use std::process::{Command, Stdio};

/// The stdout of `ccting --help` when it exits 0; None when it cannot be started or exits otherwise.
pub(crate) fn read_help(ccting: &Path) -> Option<String> {
    Command::new(ccting)
        .args(probe_args(true))
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .output()
        .ok()
        .filter(|output| output.status.success())
        .map(|output| String::from_utf8_lossy(&output.stdout).into_owned())
}
