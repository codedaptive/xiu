//! side_hash: a side's hash now, None when nothing is at its path; a link-hashed side is observed without following.

use super::{current_hash, Side};
use crate::hash::link_hash;
use crate::walls::Fence;
use crate::write::resolve_target::resolve_target;
use crate::FilesError;
use std::io::ErrorKind;
use std::path::Path;

pub(crate) fn side_hash(root: &Path, fence: Fence<'_>, side: &Side) -> Result<Option<String>, FilesError> {
    if !side.link_hashed {
        return current_hash(&resolve_target(root, fence.walls, &side.path, true)?);
    }
    let path = resolve_target(root, fence.walls, &side.path, false)?;
    match std::fs::symlink_metadata(&path) {
        Err(source) if source.kind() == ErrorKind::NotFound => Ok(None),
        Err(source) => Err(FilesError::Disk { path, action: "read", source }),
        Ok(metadata) if metadata.file_type().is_symlink() => match std::fs::read_link(&path) {
            Ok(text) => Ok(Some(link_hash(&text))),
            Err(source) => Err(FilesError::Disk { path, action: "read", source }),
        },
        Ok(_) => Ok(current_hash(&path)?.map(|hash| format!("not a link: {hash}"))),
    }
}
