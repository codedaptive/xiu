use super::{plan_undo_on, BatchOutcome};
use crate::disk::RealDisk;
use crate::FilesError;
use std::path::Path;

pub fn plan_undo_within(root: &Path, walls: Option<&str>, batch_id: &str) -> Result<BatchOutcome, FilesError> {
    plan_undo_on(&RealDisk, root, walls, batch_id)
}
