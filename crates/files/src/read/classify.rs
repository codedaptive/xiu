use crate::FilesError;
use std::io::{self, ErrorKind};
use std::path::Path;

#[cfg(test)]
#[path = "classify_tests.rs"]
mod classify_tests;

pub(crate) fn classify(path: &Path, read: io::Result<Vec<u8>>) -> Result<Option<Vec<u8>>, FilesError> {
    match read {
        Ok(bytes) => Ok(Some(bytes)),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(None),
        Err(source) => Err(FilesError::Disk { path: path.to_path_buf(), action: "read", source }),
    }
}
