use super::delete_file_within_on;
use crate::disk::RealDisk;
use crate::FilesError;
use std::path::Path;

pub fn delete_file_within(root: &Path, walls: Option<&str>, path: &Path) -> Result<(), FilesError> {
    delete_file_within_on(&RealDisk, root, walls, path)
}
