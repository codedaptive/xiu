//! apply_item: make one batch item's change on disk, each file written or removed whole.

use super::BatchItem;
use crate::walls::Fence;
use crate::write::create_link::create_link;
use crate::write::resolve_target::resolve_target;
use crate::{create_atomic, create_atomic_within, delete_file, delete_file_within, write_atomic, write_atomic_within};
use crate::FilesError;
use std::path::Path;

/// `old_bytes` is what the item's path held before the batch; a Move writes them at its destination. `link` is the
/// target text when the item's path was a symlink; a Move makes a link with that text at its destination and then
/// removes the source link itself, never reading through it. With a fence each file goes through the `_within`
/// form with the item's relative path, so a symlink is written through and a link removed itself, and a moved link
/// is made at its destination's own location after it is checked; without one each path is joined to `root` and
/// written as given.
pub(crate) fn apply_item(
    root: &Path,
    fence: Option<Fence<'_>>,
    item: &BatchItem,
    old_bytes: Option<&[u8]>,
    link: Option<&Path>,
) -> Result<(), FilesError> {
    let create = |path: &Path, bytes: &[u8]| match fence {
        Some(Fence { walls }) => create_atomic_within(root, walls, path, bytes),
        None => create_atomic(&root.join(path), bytes),
    };
    let make_link = |path: &Path, text: &Path| match fence {
        Some(Fence { walls }) => create_link(&resolve_target(root, walls, path, false)?, text),
        None => create_link(&root.join(path), text),
    };
    let delete = |path: &Path| match fence {
        Some(Fence { walls }) => delete_file_within(root, walls, path),
        None => delete_file(&root.join(path)),
    };
    match item {
        BatchItem::Write { path, old_hash: None, bytes } => {
            create_parent(&root.join(path))?;
            create(path, bytes)
        }
        BatchItem::Write { path, old_hash: Some(_), bytes } => match fence {
            Some(Fence { walls }) => write_atomic_within(root, walls, path, bytes),
            None => write_atomic(&root.join(path), bytes),
        },
        BatchItem::Move { path, destination, .. } => {
            let parent = || create_parent(&root.join(destination));
            match (link, old_bytes) {
                (Some(text), _) => parent().and_then(|()| make_link(destination, text))?,
                (None, Some(bytes)) => parent().and_then(|()| create(destination, bytes))?,
                (None, None) => return Err(FilesError::Missing { path: root.join(path) }),
            }
            delete(path)
        }
        BatchItem::Delete { path, .. } => delete(path),
    }
}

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
