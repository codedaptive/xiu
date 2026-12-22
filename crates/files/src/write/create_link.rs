#[cfg(unix)]
use super::create_error::create_error;
use crate::disk::Disk;
use crate::FilesError;
use std::path::Path;

#[cfg(unix)]
pub(crate) fn create_link(disk: &dyn Disk, path: &Path, text: &Path) -> Result<(), FilesError> {
    disk.symlink(text, path).map_err(|source| create_error(disk, path, "create the link", source))
}

#[cfg(not(unix))]
pub(crate) fn create_link(_disk: &dyn Disk, path: &Path, _text: &Path) -> Result<(), FilesError> {
    Err(super::link_unsupported::link_unsupported(path))
}
