//! restore_side: put one side back as it was before its batch: its old bytes written whole, its symlink made again,
//! or the file deleted.

use super::Side;
use crate::walls::Fence;
use crate::write::create_link::create_link;
use crate::write::create_link_within::create_link_within;
use crate::write::create_parent::create_parent;
use crate::{delete_file, delete_file_within, write_atomic, write_atomic_within, FilesError};
use std::path::Path;

/// With a fence the side goes through the `_within` forms with its relative path, so a symlink is written through,
/// a link removed itself, and a written side's missing parent folders are made inside the root and walls; without
/// one the path is joined to `root`, a written side's parent folders are made as needed, and it is written as given.
/// A link is made at its own location, checked against the root and walls with a fence; its text is never read
/// through.
pub(crate) fn restore_side(root: &Path, fence: Option<Fence<'_>>, side: &Side) -> Result<(), FilesError> {
    let path = root.join(&side.path);
    if let Some(link) = &side.link {
        return match fence {
            Some(Fence { walls }) => create_link_within(root, walls, &side.path, link).map(drop),
            None => create_parent(&path).and_then(|()| create_link(&path, link)),
        };
    }
    let Some(bytes) = &side.old_bytes else {
        return match fence {
            Some(Fence { walls }) => delete_file_within(root, walls, &side.path),
            None => delete_file(&path),
        };
    };
    match fence {
        Some(Fence { walls }) => write_atomic_within(root, walls, &side.path, bytes),
        None => create_parent(&path).and_then(|()| write_atomic(&path, bytes)),
    }
}
