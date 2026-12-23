use super::read_current_at_on;
use crate::disk::RealDisk;
use crate::FilesError;
use std::path::Path;

pub fn read_current_at(root: &Path, path: &Path) -> Result<Option<Vec<u8>>, FilesError> {
    read_current_at_on(&RealDisk, root, path)
}
