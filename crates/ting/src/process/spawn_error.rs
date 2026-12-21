use crate::ting_error::TingError;

pub(crate) fn spawn_error(_error: std::io::Error) -> TingError {
    TingError::NotAvailable
}
