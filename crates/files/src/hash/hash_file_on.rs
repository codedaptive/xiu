use crate::disk::Disk;
use crate::{hash_bytes, read_current, FilesError};
use std::path::Path;

pub(crate) fn hash_file_on(disk: &dyn Disk, path: &Path) -> Result<String, FilesError> {
    match read_current(disk, path)? {
        Some(bytes) => Ok(hash_bytes(&bytes)),
        None => Err(FilesError::Missing { path: path.to_path_buf() }),
    }
}
