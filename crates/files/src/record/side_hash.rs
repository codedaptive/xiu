//! side_hash: a side's hash now, None when nothing is at its path; a link-hashed side is observed without following.

use super::{current_hash, Side};
use crate::hash::link_hash;
use crate::walls::Fence;
use crate::write::read_location::read_location;
use crate::FilesError;
use std::io::ErrorKind;
use std::path::Path;

/// The one way a recorded side is observed. A side whose hashes are of file bytes is hashed through current_hash at
/// its read location followed through a symlink: with a fence a link out of the root or walls, or a dangling one, is
/// Refused before anything is read. A link-hashed side is looked at, at its own location, with symlink_metadata: a
/// symlink gives link_hash of its own target text, a dangling one included. A regular file there gives
/// `not a link: <hash of its bytes>`, never a link hash, so it is Stale: the record's link field made this a link
/// side, and a file is undone as a file only for a side the record holds with no link; a folder there is a Disk error.
pub(crate) fn side_hash(root: &Path, fence: Option<Fence<'_>>, side: &Side) -> Result<Option<String>, FilesError> {
    if !side.link_hashed {
        return current_hash(&read_location(root, fence, &side.path, true)?);
    }
    let path = read_location(root, fence, &side.path, false)?;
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
