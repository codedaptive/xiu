//! side_hash: a side's hash now, None when nothing is at its path; a link-hashed side is observed without following.

use super::{current_hash, Side};
use crate::hash::link_hash;
use crate::FilesError;
use std::io::ErrorKind;
use std::path::Path;

/// A side whose hashes are of file bytes is hashed through current_hash, following a symlink. A link-hashed side is
/// looked at with symlink_metadata: a symlink gives the hash of its own target text, a dangling one included; anything
/// else gives the hash of its bytes, which matches neither of the side's link hashes, so it is Stale.
pub(crate) fn side_hash(root: &Path, side: &Side) -> Result<Option<String>, FilesError> {
    let path = root.join(&side.path);
    if !side.link_hashed {
        return current_hash(&path);
    }
    match std::fs::symlink_metadata(&path) {
        Err(source) if source.kind() == ErrorKind::NotFound => Ok(None),
        Err(source) => Err(FilesError::Disk { path, action: "read", source }),
        Ok(metadata) if metadata.file_type().is_symlink() => match std::fs::read_link(&path) {
            Ok(text) => Ok(Some(link_hash(&text))),
            Err(source) => Err(FilesError::Disk { path, action: "read", source }),
        },
        Ok(_) => current_hash(&path),
    }
}
