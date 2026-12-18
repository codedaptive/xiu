use super::create_error::create_error;
use super::write_temp::write_temp;
use crate::disk::Disk;
use crate::FilesError;
use std::io;
use std::path::Path;

pub(crate) fn create_atomic_with(
    disk: &dyn Disk,
    path: &Path,
    bytes: &[u8],
    remove: impl FnOnce(&Path) -> io::Result<()>,
) -> Result<(), FilesError> {
    let temp = write_temp(disk, path, bytes)?;
    let linked = disk.hard_link(&temp, path);
    let _ = remove(&temp);
    linked.map_err(|source| create_error(disk, path, "create", source))
}
