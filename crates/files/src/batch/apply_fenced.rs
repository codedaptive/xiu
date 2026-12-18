use super::{apply_item, prepare_batch, write_record, BatchItem, BatchOutcome, StopHook};
use crate::record::{from_hex, record_path, restore_record, BatchRecord, BatchState};
use crate::walls::Fence;
use crate::write::remove_made_folders::remove_made_folders;
use crate::{delete_file_within, FilesError};
use std::path::{Path, PathBuf};

pub(crate) fn apply_fenced(
    root: &Path,
    fence: Fence<'_>,
    canonical: &[u8],
    items: &[BatchItem],
    stop: Option<&dyn StopHook>,
) -> Result<BatchOutcome, FilesError> {
    let (record, outcome) = prepare_batch(root, fence, canonical, items)?;
    if outcome.already_done {
        return Ok(outcome);
    }
    write_record(root, &record)?;
    let mut made = Vec::new();
    for (written, (item, file)) in (1..).zip(items.iter().zip(&record.files)) {
        let old_bytes = file.old_content.as_deref().and_then(from_hex);
        if let Err(error) = apply_item(root, fence, item, old_bytes.as_deref(), file.link.as_deref(), &mut made) {
            roll_back(root, fence, &record, &made);
            return Err(error);
        }
        if let Some(hook) = stop {
            hook.after_item(written);
        }
    }
    write_record(root, &BatchRecord { state: BatchState::Done, ..record })?;
    Ok(outcome)
}

/// Puts back what the batch wrote so far, then removes the empty folders its writes made (`made`, in creation order)
/// deepest first, then drops its record, deleted held to the root, not the walls. If the restore fails, the record
/// stays pending and the folders stay with it: the next call's recovery puts the files back but does not remove
/// folders. The item's error is the one the caller gets either way.
fn roll_back(root: &Path, fence: Fence<'_>, record: &BatchRecord, made: &[PathBuf]) {
    if restore_record(root, fence, record, false).is_err() {
        return;
    }
    remove_made_folders(made);
    // Ignored: the files are back as they were, and a record left behind is recovered as a no-op.
    if let Ok(path) = record_path(root, &record.batch_id) {
        let _ = delete_file_within(root, None, &path);
    }
}
