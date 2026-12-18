use crate::probe_args::probe_args;
use std::path::Path;
use std::process::{Command, Stdio};

pub(crate) fn read_help(ccting: &Path) -> Option<String> {
    Command::new(ccting)
        .args(probe_args())
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .output()
        .ok()
        .filter(|output| output.status.success())
        .map(|output| String::from_utf8_lossy(&output.stdout).into_owned())
}
