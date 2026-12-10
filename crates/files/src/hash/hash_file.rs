//! hash_file: the hash of a file's bytes on disk, or why they could not be read.

use crate::{hash_bytes, FilesError};
use std::io::ErrorKind;
use std::path::Path;

pub fn hash_file(path: &Path) -> Result<String, FilesError> {
    match std::fs::read(path) {
        Ok(bytes) => Ok(hash_bytes(&bytes)),
        Err(source) if source.kind() == ErrorKind::NotFound => {
            Err(FilesError::Missing { path: path.to_path_buf() })
        }
        Err(source) => Err(FilesError::Disk { path: path.to_path_buf(), action: "read", source }),
    }
}
