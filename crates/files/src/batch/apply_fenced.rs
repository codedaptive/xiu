//! apply_fenced: the body apply_batch and apply_batch_within share; every item's change or none, behind a pending
//! record that recovery can undo after a kill.

use super::{apply_item, prepare_batch, remove_made_folders, stop_after, write_record, BatchItem, BatchOutcome};
use crate::record::{from_hex, record_path, restore_record, BatchRecord, BatchState};
use crate::walls::Fence;
use crate::{delete_file, delete_file_within, FilesError};
use std::path::{Path, PathBuf};

/// The record is written `pending` before any file and rewritten `done` after the last, where it stays as the
/// receipt undo reads. `XIU_TEST_STOP_AFTER=<n>` (tests only) exits the process with status 9 right after the n-th
/// item is written, leaving the record pending as a kill would. The fence is passed down the whole chain.
pub(crate) fn apply_fenced(
    root: &Path,
    fence: Option<Fence<'_>>,
    canonical: &[u8],
    items: &[BatchItem],
) -> Result<BatchOutcome, FilesError> {
    let (record, outcome) = prepare_batch(root, fence, canonical, items)?;
    if outcome.already_done {
        return Ok(outcome);
    }
    write_record(root, fence, &record)?;
    let stop = stop_after(std::env::var("XIU_TEST_STOP_AFTER").ok().as_deref());
    let mut made = Vec::new();
    for (written, (item, file)) in (1..).zip(items.iter().zip(&record.files)) {
        let old_bytes = file.old_content.as_deref().and_then(from_hex);
        if let Err(error) = apply_item(root, fence, item, old_bytes.as_deref(), file.link.as_deref(), &mut made) {
            roll_back(root, fence, &record, &made);
            return Err(error);
        }
        if stop == Some(written) {
            std::process::exit(9);
        }
    }
    write_record(root, fence, &BatchRecord { state: BatchState::Done, ..record })?;
    Ok(outcome)
}

/// Puts back what the batch wrote so far, then removes the empty folders its fenced writes made (`made`, in creation
/// order) deepest first, then drops its record. If the restore fails, the record stays pending and the folders stay
/// with it: the next call's recovery puts the files back but does not remove folders. The item's error is the one the
/// caller gets either way. Without a fence `made` is empty, so folders an unfenced batch made stay. With a fence the
/// record is deleted held to the root, not the walls; without one it is deleted as given.
fn roll_back(root: &Path, fence: Option<Fence<'_>>, record: &BatchRecord, made: &[PathBuf]) {
    if restore_record(root, fence, record, false).is_err() {
        return;
    }
    remove_made_folders(made);
    // Ignored: the files are back as they were, and a record left behind is recovered as a no-op.
    if let Ok(path) = record_path(root, &record.batch_id) {
        let _ = match fence {
            Some(_) => delete_file_within(root, None, &path),
            None => delete_file(&path),
        };
    }
}
