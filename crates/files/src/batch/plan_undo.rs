//! plan_undo: what undo_batch would put back, checked against the disk, with nothing written.

use super::{done_record, BatchOutcome};
use crate::record::restore_record;
use crate::FilesError;
use std::path::Path;

pub fn plan_undo(root: &Path, batch_id: &str) -> Result<BatchOutcome, FilesError> {
    let record = done_record(root, batch_id)?;
    let files = restore_record(root, &record, true)?;
    Ok(BatchOutcome { batch_id: record.batch_id, already_done: files.is_empty(), files })
}
