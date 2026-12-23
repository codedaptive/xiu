use super::{current_hash, Side};
use crate::disk::{Disk, EntryKind};
use crate::hash::link_hash;
use crate::walls::Fence;
use crate::write::rekey_error::rekey_error;
use crate::write::resolve_target::resolve_target;
use crate::FilesError;
use std::io::ErrorKind;
use std::path::Path;

pub(crate) fn side_hash(
    disk: &dyn Disk,
    root: &Path,
    fence: Fence<'_>,
    side: &Side,
) -> Result<Option<String>, FilesError> {
    if !side.link_hashed {
        return current_hash(disk, &resolve_target(disk, root, fence.walls, &side.path, true)?)
            .map_err(|error| rekey_error(&side.path, error));
    }
    let path = resolve_target(disk, root, fence.walls, &side.path, false)?;
    match disk.symlink_metadata(&path) {
        Err(source) if source.kind() == ErrorKind::NotFound => Ok(None),
        Err(source) => Err(FilesError::Disk { path: side.path.clone(), action: "read", source }),
        Ok(metadata) if metadata.kind == EntryKind::Symlink => match disk.read_link(&path) {
            Ok(text) => Ok(Some(link_hash(&text))),
            Err(source) => Err(FilesError::Disk { path: side.path.clone(), action: "read", source }),
        },
        Ok(_) => Ok(current_hash(disk, &path)
            .map_err(|error| rekey_error(&side.path, error))?
            .map(|hash| format!("not a link: {hash}"))),
    }
}
