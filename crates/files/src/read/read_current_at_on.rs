use super::read_regular::read_regular;
use crate::disk::Disk;
use crate::FilesError;
use std::path::Path;

pub fn read_current_at_on(
    disk: &dyn Disk, root: &Path, path: &Path,
) -> Result<Option<Vec<u8>>, FilesError> {
    crate::record::check_batch_path(path)?;
    read_regular(disk, &root.join(path), path)
}
