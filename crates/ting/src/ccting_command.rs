use std::ffi::OsString;
use std::path::Path;
use std::process::{Command, Stdio};

pub(crate) fn ccting_command(program: &Path, args: &[OsString], piped_stdin: bool) -> Command {
    let mut process = Command::new(program);
    process
        .args(args)
        .stdin(if piped_stdin { Stdio::piped() } else { Stdio::null() })
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    process
}
