use super::{relative_error, restore_done, BatchOutcome};
use crate::disk::RealDisk;
use crate::walls::Fence;
use crate::FilesError;
use std::path::Path;

pub fn plan_undo_within(root: &Path, walls: Option<&str>, batch_id: &str) -> Result<BatchOutcome, FilesError> {
    restore_done(&RealDisk, root, Fence { walls }, batch_id, true).map_err(|error| relative_error(root, error))
}
