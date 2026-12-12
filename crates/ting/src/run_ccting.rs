// Runs one typed ccting call on a folder and returns its answer text: the runner every typed call shares.
use crate::ccting_command::ccting_command;
use crate::check_index_root::check_index_root;
use crate::locate_ccting::locate_ccting;
use crate::read_output::read_output;
use crate::ting_error::TingError;
use crate::wait_error::wait_error;
use std::io::Write;
use std::path::Path;

/// Runs `ccting <command> --path <repo> --json <operands>...`, giving it `stdin` when there is some, and returns
/// its stdout. The folder reaches ccting only as `--path`, so a relative `repo` is relative to this process's
/// working directory. `repo` must be an existing folder, else `NotAvailable`. ccting answers from the nearest
/// index at or above `--path`: an answer whose `indexState` names another folder's index is `OutsideRepo`, and a
/// `repo` with no index at or above it is `Failed` with ccting's stderr (exit 1). No `ccting` on PATH, or one
/// that cannot be started, is `NotAvailable`.
pub(crate) fn run_ccting(
    repo: &Path,
    command: &str,
    operands: &[&str],
    stdin: Option<&[u8]>,
) -> Result<String, TingError> {
    // The canonical path is compared because ccting reports the canonical root (`/private/var` on macOS);
    // check_index_root drops the Windows verbatim prefix (`\\?\`) that canonicalize adds there.
    let root = std::fs::canonicalize(repo).map_err(|_| TingError::NotAvailable)?;
    if !root.is_dir() {
        return Err(TingError::NotAvailable);
    }
    let ccting = locate_ccting().ok_or(TingError::NotAvailable)?;
    let mut child = ccting_command(&ccting, command, repo, operands, stdin.is_some())
        .spawn()
        .map_err(|_| TingError::NotAvailable)?;
    // The input is written from its own thread while this one reads the output, so a large input cannot fill
    // the pipe while ccting waits for its stdout to be read. The pipe is dropped when the write ends, which closes
    // ccting's stdin. A write error means ccting stopped reading; its exit and stderr then say why.
    let pipe = child.stdin.take();
    let output = std::thread::scope(|scope| {
        if let (Some(mut pipe), Some(bytes)) = (pipe, stdin) {
            scope.spawn(move || {
                let _ = pipe.write_all(bytes);
            });
        }
        child.wait_with_output()
    })
    .map_err(wait_error)?;
    let text = read_output(output.status.code(), output.stdout, output.stderr)?;
    check_index_root(&text, &root)?;
    Ok(text)
}
