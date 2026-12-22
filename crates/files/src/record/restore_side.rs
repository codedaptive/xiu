use super::Side;
use crate::disk::Disk;
use crate::walls::Fence;
use crate::write::create_link_within::create_link_within;
use crate::write::{delete_file_within_on, write_atomic_within_on};
use crate::FilesError;
use std::path::Path;

pub(crate) fn restore_side(
    disk: &dyn Disk,
    root: &Path,
    Fence { walls }: Fence<'_>,
    side: &Side,
) -> Result<(), FilesError> {
    if let Some(link) = &side.link {
        return create_link_within(disk, root, walls, &side.path, link).map(drop);
    }
    match &side.old_bytes {
        Some(bytes) => write_atomic_within_on(disk, root, walls, &side.path, bytes),
        None => delete_file_within_on(disk, root, walls, &side.path),
    }
}
