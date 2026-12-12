//! restore_side: put one side back as it was before its batch: its old bytes written whole, its symlink made again,
//! or the file deleted.

use super::Side;
use crate::walls::Fence;
use crate::write::create_link_within::create_link_within;
use crate::{delete_file_within, write_atomic_within, FilesError};
use std::path::Path;

/// The side goes through the `_within` forms with its relative path, so a symlink is written through, a link removed
/// itself, and a written side's missing parent folders are made inside the root and walls. A link is made at its own
/// location, checked against the root and walls; its text is never read through.
pub(crate) fn restore_side(root: &Path, Fence { walls }: Fence<'_>, side: &Side) -> Result<(), FilesError> {
    if let Some(link) = &side.link {
        return create_link_within(root, walls, &side.path, link).map(drop);
    }
    match &side.old_bytes {
        Some(bytes) => write_atomic_within(root, walls, &side.path, bytes),
        None => delete_file_within(root, walls, &side.path),
    }
}
