// Turns how ccting exited and what it printed into its answer text or a TingError.
use crate::ting_error::TingError;

/// Exit 0: stdout as text (`Unreadable` when it is not UTF-8). Any other exit, or a signal (`code` `None`):
/// `Failed` with the stderr.
pub(crate) fn read_output(code: Option<i32>, stdout: Vec<u8>, stderr: Vec<u8>) -> Result<String, TingError> {
    if code != Some(0) {
        return Err(TingError::Failed { code, stderr: String::from_utf8_lossy(&stderr).into_owned() });
    }
    String::from_utf8(stdout).map_err(|error| TingError::Unreadable { detail: error.to_string() })
}
