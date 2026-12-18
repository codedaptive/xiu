use super::Side;
use crate::disk::RealDisk;
use crate::walls::Fence;
use crate::write::create_link_within::create_link_within;
use crate::{delete_file_within, write_atomic_within, FilesError};
use std::path::Path;

pub(crate) fn restore_side(root: &Path, Fence { walls }: Fence<'_>, side: &Side) -> Result<(), FilesError> {
    if let Some(link) = &side.link {
        return create_link_within(&RealDisk, root, walls, &side.path, link).map(drop);
    }
    match &side.old_bytes {
        Some(bytes) => write_atomic_within(root, walls, &side.path, bytes),
        None => delete_file_within(root, walls, &side.path),
    }
}
