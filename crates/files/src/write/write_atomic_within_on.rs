use super::write_atomic_made::write_atomic_made;
use crate::disk::Disk;
use crate::FilesError;
use std::path::Path;

pub(crate) fn write_atomic_within_on(
    disk: &dyn Disk,
    root: &Path,
    walls: Option<&str>,
    path: &Path,
    bytes: &[u8],
) -> Result<(), FilesError> {
    write_atomic_made(disk, root, walls, path, bytes).map(drop)
}
