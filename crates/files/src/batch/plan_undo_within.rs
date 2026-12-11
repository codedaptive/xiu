//! plan_undo_within: what undo_batch_within would put back, checked against the root, the walls and the disk, with
//! nothing written.

use super::{relative_error, restore_done, BatchOutcome};
use crate::walls::Fence;
use crate::FilesError;
use std::path::Path;

/// As undo_batch_within, with nothing written. `walls` is the CODETEAM_ZONE_WALLS value from the caller. An error names
/// its path relative to `root`.
pub fn plan_undo_within(root: &Path, walls: Option<&str>, batch_id: &str) -> Result<BatchOutcome, FilesError> {
    restore_done(root, Some(Fence { walls }), batch_id, true).map_err(|error| relative_error(root, error))
}
