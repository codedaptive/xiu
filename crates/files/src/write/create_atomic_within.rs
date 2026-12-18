use super::create_atomic_within_on;
use crate::disk::RealDisk;
use crate::FilesError;
use std::path::Path;

pub fn create_atomic_within(root: &Path, walls: Option<&str>, path: &Path, bytes: &[u8]) -> Result<(), FilesError> {
    create_atomic_within_on(&RealDisk, root, walls, path, bytes)
}
