use super::{relative_error, restore_done, BatchOutcome};
use crate::disk::Disk;
use crate::walls::Fence;
use crate::FilesError;
use std::path::Path;

pub fn undo_batch_on(
    disk: &dyn Disk,
    root: &Path,
    walls: Option<&str>,
    batch_id: &str,
) -> Result<BatchOutcome, FilesError> {
    restore_done(disk, root, Fence { walls }, batch_id, false)
        .map_err(|error| relative_error(root, error))
}
