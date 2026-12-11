//! restore_done: the body undo_batch, plan_undo and their `_within` forms share; put back what a finished batch
//! changed, or with dry_run say what that would do.

use super::{done_record, BatchOutcome};
use crate::record::restore_record;
use crate::walls::Fence;
use crate::FilesError;
use std::path::Path;

/// The record is kept, so the undo can be repeated: files already back at their old hash are skipped, and nothing
/// left to put back answers `already_done`.
pub(crate) fn restore_done(
    root: &Path,
    fence: Option<Fence<'_>>,
    batch_id: &str,
    dry_run: bool,
) -> Result<BatchOutcome, FilesError> {
    let record = done_record(root, fence, batch_id)?;
    let files = restore_record(root, fence, &record, dry_run)?;
    Ok(BatchOutcome { batch_id: record.batch_id, already_done: files.is_empty(), files })
}
