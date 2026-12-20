use std::io::{Error, ErrorKind};

pub(super) fn create_new_error(error: Error, exists: bool) -> Error {
    if error.kind() == ErrorKind::PermissionDenied && exists {
        Error::new(ErrorKind::AlreadyExists, error)
    } else {
        error
    }
}
