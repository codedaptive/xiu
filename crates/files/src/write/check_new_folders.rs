use super::check_new_folders_on;
use crate::disk::RealDisk;
use crate::FilesError;
use std::path::Path;

pub fn check_new_folders(root: &Path, walls: Option<&str>, path: &Path) -> Result<(), FilesError> {
    check_new_folders_on(&RealDisk, root, walls, path)
}
