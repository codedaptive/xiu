//! plan_undo: what undo_batch would put back, checked against the disk, with nothing written.

use super::{done_record, relative_error, BatchOutcome};
use crate::record::restore_record;
use crate::FilesError;
use std::path::Path;

/// An error names its path relative to `root`.
pub fn plan_undo(root: &Path, batch_id: &str) -> Result<BatchOutcome, FilesError> {
    restore_done(root, batch_id).map_err(|error| relative_error(root, error))
}

fn restore_done(root: &Path, batch_id: &str) -> Result<BatchOutcome, FilesError> {
    let record = done_record(root, batch_id)?;
    let files = restore_record(root, &record, true)?;
    Ok(BatchOutcome { batch_id: record.batch_id, already_done: files.is_empty(), files })
}
