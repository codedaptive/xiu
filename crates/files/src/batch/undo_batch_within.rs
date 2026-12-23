use super::{undo_batch_on, BatchOutcome};
use crate::disk::RealDisk;
use crate::FilesError;
use std::path::Path;

pub fn undo_batch_within(root: &Path, walls: Option<&str>, batch_id: &str) -> Result<BatchOutcome, FilesError> {
    undo_batch_on(&RealDisk, root, walls, batch_id)
}
