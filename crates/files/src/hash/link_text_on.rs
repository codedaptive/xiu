use crate::write::is_link::is_link;
use crate::{Disk, FilesError};
use std::path::{Path, PathBuf};

pub fn link_text_on(disk: &dyn Disk, location: &Path, named: &Path) -> Result<Option<PathBuf>, FilesError> {
    if !is_link(disk, location) {
        return Ok(None);
    }
    disk.read_link(location)
        .map(Some)
        .map_err(|source| FilesError::Disk { path: named.to_path_buf(), action: "read", source })
}
