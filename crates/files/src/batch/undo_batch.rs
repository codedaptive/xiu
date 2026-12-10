//! undo_batch: put every file a finished batch changed back as it was; a repeat finds nothing left to do.

use super::{done_record, relative_error, BatchOutcome};
use crate::record::restore_record;
use crate::FilesError;
use std::path::Path;

/// The record is kept, so the undo can be repeated: files already back at their old hash are skipped.
/// An error names its path relative to `root`.
pub fn undo_batch(root: &Path, batch_id: &str) -> Result<BatchOutcome, FilesError> {
    restore_done(root, batch_id).map_err(|error| relative_error(root, error))
}

fn restore_done(root: &Path, batch_id: &str) -> Result<BatchOutcome, FilesError> {
    let record = done_record(root, batch_id)?;
    let files = restore_record(root, &record, false)?;
    Ok(BatchOutcome { batch_id: record.batch_id, already_done: files.is_empty(), files })
}
