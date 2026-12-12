//! undo_batch_within: put every file a finished batch changed back as it was, inside the root and walls; a repeat
//! finds nothing left to do.

use super::{relative_error, restore_done, BatchOutcome};
use crate::walls::Fence;
use crate::FilesError;
use std::path::Path;

/// Every file is resolved through its symlinks and held to the canonical root and the walls before any is touched,
/// and the record is read from `.xiu/batches` held to the root. `walls` is the CODETEAM_ZONE_WALLS value from the
/// caller. An error names its path relative to `root`.
pub fn undo_batch_within(root: &Path, walls: Option<&str>, batch_id: &str) -> Result<BatchOutcome, FilesError> {
    restore_done(root, Fence { walls }, batch_id, false).map_err(|error| relative_error(root, error))
}
