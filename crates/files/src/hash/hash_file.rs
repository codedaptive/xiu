use super::hash_file_on;
use crate::disk::RealDisk;
use crate::FilesError;
use std::path::Path;

pub fn hash_file(path: &Path) -> Result<String, FilesError> {
    hash_file_on(&RealDisk, path)
}
