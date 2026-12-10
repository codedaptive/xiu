//! apply_batch: make every item's change or none, behind a pending record that recovery can undo after a kill.

use super::{apply_item, prepare_batch, relative_error, stop_after, write_record, BatchItem, BatchOutcome};
use crate::record::{from_hex, record_path, restore_record, BatchRecord, BatchState};
use crate::{delete_file, FilesError};
use std::path::Path;

/// The record is written `pending` before any file and rewritten `done` after the last, where it stays as the
/// receipt undo reads. `XIU_TEST_STOP_AFTER=<n>` (tests only) exits the process with status 9 right after the n-th
/// item is written, leaving the record pending as a kill would. An error names its path relative to `root`.
pub fn apply_batch(root: &Path, canonical: &[u8], items: &[BatchItem]) -> Result<BatchOutcome, FilesError> {
    apply_all(root, canonical, items).map_err(|error| relative_error(root, error))
}

fn apply_all(root: &Path, canonical: &[u8], items: &[BatchItem]) -> Result<BatchOutcome, FilesError> {
    let (record, outcome) = prepare_batch(root, canonical, items)?;
    if outcome.already_done {
        return Ok(outcome);
    }
    write_record(root, &record)?;
    let stop = stop_after(std::env::var("XIU_TEST_STOP_AFTER").ok().as_deref());
    for (written, (item, file)) in (1..).zip(items.iter().zip(&record.files)) {
        let old_bytes = file.old_content.as_deref().and_then(from_hex);
        if let Err(error) = apply_item(root, item, old_bytes.as_deref()) {
            roll_back(root, &record);
            return Err(error);
        }
        if stop == Some(written) {
            std::process::exit(9);
        }
    }
    write_record(root, &BatchRecord { state: BatchState::Done, ..record })?;
    Ok(outcome)
}

/// Puts back what the batch wrote so far and drops its record. If the restore fails, the record stays pending and the
/// next call's recovery finishes the job; the item's error is the one the caller gets either way.
fn roll_back(root: &Path, record: &BatchRecord) {
    if restore_record(root, record, false).is_err() {
        return;
    }
    // Ignored: the files are back as they were, and a record left behind is recovered as a no-op.
    if let Ok(path) = record_path(root, &record.batch_id) {
        let _ = delete_file(&path);
    }
}
