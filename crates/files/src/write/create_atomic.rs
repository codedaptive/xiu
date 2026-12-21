use super::create_atomic_with::create_atomic_with;
use crate::disk::Disk;
use crate::FilesError;
use std::path::Path;

pub(crate) fn create_atomic(disk: &dyn Disk, path: &Path, bytes: &[u8]) -> Result<(), FilesError> {
    create_atomic_with(disk, path, bytes, |temp| disk.remove_file(temp))
}
