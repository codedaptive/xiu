//! apply_item: make one batch item's change on disk, each file written or removed whole.

use super::BatchItem;
use crate::{create_atomic, delete_file, write_atomic, FilesError};
use std::path::Path;

/// `old_bytes` is what the item's path held before the batch; a Move writes them at its destination.
pub(crate) fn apply_item(root: &Path, item: &BatchItem, old_bytes: Option<&[u8]>) -> Result<(), FilesError> {
    match item {
        BatchItem::Write { path, old_hash: None, bytes } => {
            let path = root.join(path);
            create_parent(&path)?;
            create_atomic(&path, bytes)
        }
        BatchItem::Write { path, old_hash: Some(_), bytes } => write_atomic(&root.join(path), bytes),
        BatchItem::Move { path, destination, .. } => {
            let source = root.join(path);
            let Some(bytes) = old_bytes else {
                return Err(FilesError::Missing { path: source });
            };
            let destination = root.join(destination);
            create_parent(&destination)?;
            create_atomic(&destination, bytes)?;
            delete_file(&source)
        }
        BatchItem::Delete { path, .. } => delete_file(&root.join(path)),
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
