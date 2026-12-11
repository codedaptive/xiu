//! undo_batch: put every file a finished batch changed back as it was; a repeat finds nothing left to do.

use super::{relative_error, restore_done, BatchOutcome};
use crate::FilesError;
use std::path::Path;

/// The record is kept, so the undo can be repeated: files already back at their old hash are skipped.
/// An error names its path relative to `root`.
/// Deprecated: use undo_batch_within; removed once edits, cli and refactor have moved.
pub fn undo_batch(root: &Path, batch_id: &str) -> Result<BatchOutcome, FilesError> {
    restore_done(root, None, batch_id, false).map_err(|error| relative_error(root, error))
}
