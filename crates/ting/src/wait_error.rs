// Turns a failure to collect ccting's output into the typed error.
use crate::ting_error::TingError;

/// The error for ccting's output that could not be collected after it started: `Unreadable`, since `Failed`
/// is for an exit ccting reported.
pub(crate) fn wait_error(error: std::io::Error) -> TingError {
    TingError::Unreadable { detail: format!("could not collect ccting's output: {error}") }
}
