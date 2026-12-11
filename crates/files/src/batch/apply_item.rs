//! apply_item: make one batch item's change on disk, each file written or removed whole.

use super::BatchItem;
use crate::walls::Fence;
use crate::write::create_atomic_made::create_atomic_made;
use crate::write::create_link_within::create_link_within;
use crate::write::write_atomic_made::write_atomic_made;
use crate::{delete_file_within, FilesError};
use std::path::{Path, PathBuf};

/// `old_bytes` is what the item's path held before the batch; a Move writes them at its destination. `link` is the
/// target text when the item's path was a symlink; a Move makes a link with that text at its destination and then
/// removes the source link itself, never reading through it. Each file goes through the `_within` form with the
/// item's relative path, so a symlink is written through, a link removed itself, a moved link made at its
/// destination's own location, and a new file's missing parent folders made inside the root and walls.
///
/// The folders a write makes (absolute, shallowest first) are pushed onto `made` as soon as that write succeeds, so a
/// Move whose destination was made but whose source delete then fails still hands them to the caller's roll back.
pub(crate) fn apply_item(
    root: &Path,
    Fence { walls }: Fence<'_>,
    item: &BatchItem,
    old_bytes: Option<&[u8]>,
    link: Option<&Path>,
    made: &mut Vec<PathBuf>,
) -> Result<(), FilesError> {
    match item {
        BatchItem::Write { path, old_hash: None, bytes } => made.extend(create_atomic_made(root, walls, path, bytes)?),
        BatchItem::Write { path, old_hash: Some(_), bytes } => {
            made.extend(write_atomic_made(root, walls, path, bytes)?);
        }
        BatchItem::Move { path, destination, .. } => {
            made.extend(match (link, old_bytes) {
                (Some(text), _) => create_link_within(root, walls, destination, text)?,
                (None, Some(bytes)) => create_atomic_made(root, walls, destination, bytes)?,
                (None, None) => return Err(FilesError::Missing { path: root.join(path) }),
            });
            delete_file_within(root, walls, path)?;
        }
        BatchItem::Delete { path, .. } => delete_file_within(root, walls, path)?,
    }
    Ok(())
}
