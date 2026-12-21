use crate::disk::Disk;
use crate::hash::hash_file_on;
use crate::FilesError;
use std::path::Path;

pub(crate) fn current_hash(disk: &dyn Disk, path: &Path) -> Result<Option<String>, FilesError> {
    match hash_file_on(disk, path) {
        Ok(hash) => Ok(Some(hash)),
        Err(FilesError::Missing { .. }) => Ok(None),
        Err(error) => Err(error),
    }
}
