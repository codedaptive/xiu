//! restore_side: put one side back as it was before its batch: its old bytes written whole, its symlink made again,
//! or the file deleted.

use super::Side;
use crate::walls::Fence;
use crate::write::create_link::create_link;
use crate::write::resolve_target::resolve_target;
use crate::{delete_file, delete_file_within, write_atomic, write_atomic_within, FilesError};
use std::path::Path;

/// With a fence the side goes through the `_within` forms with its relative path, so a symlink is written through
/// and a link removed itself; without one the path is joined to `root` and written as given. A link is made at its
/// own location, checked against the root and walls with a fence; its text is never read through.
pub(crate) fn restore_side(root: &Path, fence: Option<Fence<'_>>, side: &Side) -> Result<(), FilesError> {
    let path = root.join(&side.path);
    if let Some(link) = &side.link {
        create_parent(&path)?;
        return match fence {
            Some(Fence { walls }) => create_link(&resolve_target(root, walls, &side.path, false)?, link),
            None => create_link(&path, link),
        };
    }
    let Some(bytes) = &side.old_bytes else {
        return match fence {
            Some(Fence { walls }) => delete_file_within(root, walls, &side.path),
            None => delete_file(&path),
        };
    };
    create_parent(&path)?;
    match fence {
        Some(Fence { walls }) => write_atomic_within(root, walls, &side.path, bytes),
        None => write_atomic(&path, bytes),
    }
}

/// Something else may have removed the file's folder since the batch, so it is made again.
fn create_parent(path: &Path) -> Result<(), FilesError> {
    let Some(parent) = path.parent() else {
        return Ok(());
    };
    std::fs::create_dir_all(parent).map_err(|source| FilesError::Disk {
        path: path.to_path_buf(),
        action: "create the folder for",
        source,
    })
}
