use crate::ting_error::TingError;

pub(crate) fn wait_error(error: std::io::Error) -> TingError {
    TingError::Unreadable { detail: format!("could not collect ccting's output: {error}") }
}
