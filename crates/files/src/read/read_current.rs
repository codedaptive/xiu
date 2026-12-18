use super::classify::classify;
use crate::disk::Disk;
use crate::FilesError;
use std::path::Path;

pub(crate) fn read_current(disk: &dyn Disk, path: &Path) -> Result<Option<Vec<u8>>, FilesError> {
    classify(path, disk.read(path))
}
