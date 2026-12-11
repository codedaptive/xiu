//! apply_item: make one batch item's change on disk, each file written or removed whole.

use super::BatchItem;
use crate::walls::Fence;
use crate::write::create_atomic_made::create_atomic_made;
use crate::write::create_link::create_link;
use crate::write::create_link_within::create_link_within;
use crate::write::create_parent::create_parent;
use crate::write::write_atomic_made::write_atomic_made;
use crate::{create_atomic, delete_file, delete_file_within, write_atomic};
use crate::FilesError;
use std::path::{Path, PathBuf};

/// `old_bytes` is what the item's path held before the batch; a Move writes them at its destination. `link` is the
/// target text when the item's path was a symlink; a Move makes a link with that text at its destination and then
/// removes the source link itself, never reading through it. With a fence each file goes through the `_within`
/// form with the item's relative path, so a symlink is written through, a link removed itself, a moved link made at
/// its destination's own location, and a new file's missing parent folders made inside the root and walls; without
/// one each path is joined to `root`, a new file's parent folders are made as needed, and it is written as given.
///
/// The folders a fenced write makes (absolute, shallowest first) are pushed onto `made` as soon as that write
/// succeeds, so a Move whose destination was made but whose source delete then fails still hands them to the
/// caller's roll back. The unfenced forms push nothing: they make folders with create_dir_all, which does not say
/// which ones it made.
pub(crate) fn apply_item(
    root: &Path,
    fence: Option<Fence<'_>>,
    item: &BatchItem,
    old_bytes: Option<&[u8]>,
    link: Option<&Path>,
    made: &mut Vec<PathBuf>,
) -> Result<(), FilesError> {
    let create = |path: &Path, bytes: &[u8]| match fence {
        Some(Fence { walls }) => create_atomic_made(root, walls, path, bytes),
        None => create_parent(&root.join(path)).and_then(|()| create_atomic(&root.join(path), bytes)).map(|()| Vec::new()),
    };
    let make_link = |path: &Path, text: &Path| match fence {
        Some(Fence { walls }) => create_link_within(root, walls, path, text),
        None => create_parent(&root.join(path)).and_then(|()| create_link(&root.join(path), text)).map(|()| Vec::new()),
    };
    let delete = |path: &Path| match fence {
        Some(Fence { walls }) => delete_file_within(root, walls, path),
        None => delete_file(&root.join(path)),
    };
    match item {
        BatchItem::Write { path, old_hash: None, bytes } => made.extend(create(path, bytes)?),
        BatchItem::Write { path, old_hash: Some(_), bytes } => made.extend(match fence {
            Some(Fence { walls }) => write_atomic_made(root, walls, path, bytes)?,
            None => write_atomic(&root.join(path), bytes).map(|()| Vec::new())?,
        }),
        BatchItem::Move { path, destination, .. } => {
            made.extend(match (link, old_bytes) {
                (Some(text), _) => make_link(destination, text)?,
                (None, Some(bytes)) => create(destination, bytes)?,
                (None, None) => return Err(FilesError::Missing { path: root.join(path) }),
            });
            delete(path)?;
        }
        BatchItem::Delete { path, .. } => delete(path)?,
    }
    Ok(())
}
