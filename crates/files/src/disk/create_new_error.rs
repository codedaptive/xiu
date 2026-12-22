use std::io::{self, Error, ErrorKind};

pub(super) fn create_new_error(error: Error, exists: io::Result<bool>) -> Error {
    if error.kind() == ErrorKind::PermissionDenied && matches!(exists, Ok(true)) {
        Error::new(ErrorKind::AlreadyExists, error)
    } else {
        error
    }
}
