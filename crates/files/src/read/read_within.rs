use super::{read_current_side, CurrentFile};
use crate::write::canonical_root::canonical_root;
use crate::write::found_at::found_at;
use crate::write::locate::locate;
use crate::write::resolve_target::resolve_target;
use crate::{Disk, FilesError, RefusedWhy};
use std::path::Path;

pub fn read_within(
    disk: &dyn Disk,
    root: &Path,
    walls: Option<&str>,
    path: &Path,
) -> Result<Option<CurrentFile>, FilesError> {
    let location = match resolve_target(disk, root, walls, path, true) {
        Err(FilesError::Refused { why: RefusedWhy::Link, .. })
            if canonical_root(disk, root).and_then(|base| locate(disk, root, &base, path)).is_ok() =>
        {
            return Ok(None);
        }
        result => result?,
    };
    let found = found_at(disk, &location).map_err(|source| FilesError::Disk {
        path: path.to_path_buf(), action: "read", source,
    })?;
    FilesError::refuse_folder(path, found)?;
    let side = read_current_side(disk, &location, path)?;
    Ok(side.bytes.zip(side.hash).map(|(bytes, hash)| CurrentFile { bytes, hash }))
}
