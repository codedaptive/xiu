use super::read_current_side;
use crate::write::found_at::found_at;
use crate::write::resolve_target::resolve_target;
use crate::{Disk, FilesError};
use std::path::Path;

pub fn current_hash_within(
    disk: &dyn Disk,
    root: &Path,
    walls: Option<&str>,
    path: &Path,
) -> Result<Option<String>, FilesError> {
    let location = resolve_target(disk, root, walls, path, false)?;
    let found = found_at(disk, &location).map_err(|source| FilesError::Disk {
        path: path.to_path_buf(), action: "read", source,
    })?;
    if found == Some(true) {
        return Err(FilesError::refused(path, "is a folder"));
    }
    Ok(read_current_side(disk, &location, path)?.hash)
}
