//! hash_file: the hash of a file's bytes on disk, or why they could not be read.

use crate::{hash_bytes, read_current, FilesError};
use std::path::Path;

pub fn hash_file(path: &Path) -> Result<String, FilesError> {
    match read_current(path)? {
        Some(bytes) => Ok(hash_bytes(&bytes)),
        None => Err(FilesError::Missing { path: path.to_path_buf() }),
    }
}
