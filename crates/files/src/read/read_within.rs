use super::{read_current_side, CurrentFile};
use crate::write::found_at::found_at;
use crate::write::resolve_target::resolve_target;
use crate::{Disk, FilesError};
use std::path::Path;

pub fn read_within(
    disk: &dyn Disk,
    root: &Path,
    walls: Option<&str>,
    path: &Path,
) -> Result<Option<CurrentFile>, FilesError> {
    let location = match resolve_target(disk, root, walls, path, true) {
        Err(FilesError::Refused { reason, .. }) if reason == "is a dangling symlink" => return Ok(None),
        result => result?,
    };
    let found = found_at(disk, &location).map_err(|source| FilesError::Disk {
        path: path.to_path_buf(), action: "read", source,
    })?;
    if found == Some(true) {
        return Err(FilesError::refused(path, "is a folder"));
    }
    let side = read_current_side(disk, &location, path)?;
    Ok(side.bytes.zip(side.hash).map(|(bytes, hash)| CurrentFile { bytes, hash }))
}
