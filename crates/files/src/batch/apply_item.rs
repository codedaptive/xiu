use super::BatchItem;
use crate::disk::Disk;
use crate::walls::Fence;
use crate::write::create_atomic_made::create_atomic_made;
use crate::write::create_link_within::create_link_within;
use crate::write::write_atomic_made::write_atomic_made;
use crate::write::delete_file_within_on;
use crate::FilesError;
use std::path::{Path, PathBuf};

pub(crate) fn apply_item(
    disk: &dyn Disk,
    root: &Path,
    Fence { walls }: Fence<'_>,
    item: &BatchItem,
    old_bytes: Option<&[u8]>,
    link: Option<&Path>,
    made: &mut Vec<PathBuf>,
) -> Result<(), FilesError> {
    match item {
        BatchItem::Write { path, old_hash: None, bytes } => made.extend(create_atomic_made(disk, root, walls, path, bytes)?),
        BatchItem::Write { path, old_hash: Some(_), bytes } => {
            made.extend(write_atomic_made(disk, root, walls, path, bytes)?);
        }
        BatchItem::Move { path, destination, .. } => {
            made.extend(match (link, old_bytes) {
                (Some(text), _) => create_link_within(disk, root, walls, destination, text)?,
                (None, Some(bytes)) => create_atomic_made(disk, root, walls, destination, bytes)?,
                (None, None) => return Err(FilesError::Missing { path: root.join(path) }),
            });
            delete_file_within_on(disk, root, walls, path)?;
        }
        BatchItem::Delete { path, .. } => delete_file_within_on(disk, root, walls, path)?,
    }
    Ok(())
}
