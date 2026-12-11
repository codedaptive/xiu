//! plan_undo: what undo_batch would put back, checked against the disk, with nothing written.

use super::{relative_error, restore_done, BatchOutcome};
use crate::FilesError;
use std::path::Path;

/// An error names its path relative to `root`.
/// Deprecated: use plan_undo_within; removed once edits, cli and refactor have moved.
pub fn plan_undo(root: &Path, batch_id: &str) -> Result<BatchOutcome, FilesError> {
    restore_done(root, None, batch_id, true).map_err(|error| relative_error(root, error))
}
