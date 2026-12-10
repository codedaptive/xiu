//! undo_batch: put every file a finished batch changed back as it was; a repeat finds nothing left to do.

use super::{done_record, BatchOutcome};
use crate::record::restore_record;
use crate::FilesError;
use std::path::Path;

/// The record is kept, so the undo can be repeated: files already back at their old hash are skipped.
pub fn undo_batch(root: &Path, batch_id: &str) -> Result<BatchOutcome, FilesError> {
    let record = done_record(root, batch_id)?;
    let files = restore_record(root, &record, false)?;
    Ok(BatchOutcome { batch_id: record.batch_id, already_done: files.is_empty(), files })
}
