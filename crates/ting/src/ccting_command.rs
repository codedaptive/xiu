// The process command for one typed ccting call, built but not started.
use crate::ccting_args::ccting_args;
use std::path::Path;
use std::process::{Command, Stdio};

/// `ccting <command> --path <repo> --json <operands>...` with stdout and stderr piped, and stdin piped when
/// `piped_stdin` is true, else null. The folder reaches ccting only as `--path`, so no working directory is set:
/// setting one as well would make ccting resolve a relative `repo` twice.
pub(crate) fn ccting_command(
    ccting: &Path,
    command: &str,
    repo: &Path,
    operands: &[&str],
    piped_stdin: bool,
) -> Command {
    let mut process = Command::new(ccting);
    process
        .args(ccting_args(command, repo, operands))
        .stdin(if piped_stdin { Stdio::piped() } else { Stdio::null() })
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    process
}
