//! restore_side: put one side back as it was before its batch: its old bytes written whole, or the file deleted.

use super::Side;
use crate::walls::Fence;
use crate::{delete_file, delete_file_within, write_atomic, write_atomic_within, FilesError};
use std::path::Path;

/// With a fence the side goes through the `_within` forms with its relative path, so a symlink is written through
/// and a link removed itself; without one the path is joined to `root` and written as given.
pub(crate) fn restore_side(root: &Path, fence: Option<Fence<'_>>, side: &Side) -> Result<(), FilesError> {
    let path = root.join(&side.path);
    let Some(bytes) = &side.old_bytes else {
        return match fence {
            Some(Fence { walls }) => delete_file_within(root, walls, &side.path),
            None => delete_file(&path),
        };
    };
    // Something else may have removed the file's folder since the batch, so make it again.
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|source| FilesError::Disk {
            path: path.clone(),
            action: "create the folder for",
            source,
        })?;
    }
    match fence {
        Some(Fence { walls }) => write_atomic_within(root, walls, &side.path, bytes),
        None => write_atomic(&path, bytes),
    }
}
