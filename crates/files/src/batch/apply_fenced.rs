use super::{apply_item, prepare_batch, write_record, BatchItem, BatchOutcome, StopHook};
use crate::disk::Disk;
use crate::record::{from_hex, record_path, restore_record, BatchRecord, BatchState};
use crate::walls::Fence;
use crate::write::remove_made_folders::remove_made_folders;
use crate::write::delete_file_within_on;
use crate::FilesError;
use std::path::{Path, PathBuf};

pub(crate) fn apply_fenced(
    disk: &dyn Disk,
    root: &Path,
    fence: Fence<'_>,
    canonical: &[u8],
    items: &[BatchItem],
    stop: Option<&dyn StopHook>,
) -> Result<BatchOutcome, FilesError> {
    let (record, outcome) = prepare_batch(disk, root, fence, canonical, items)?;
    if outcome.already_done {
        return Ok(outcome);
    }
    write_record(disk, root, &record)?;
    let mut made = Vec::new();
    for (written, (item, file)) in (1..).zip(items.iter().zip(&record.files)) {
        let old_bytes = file.old_content.as_deref().and_then(from_hex);
        if let Err(error) = apply_item(disk, root, fence, item, old_bytes.as_deref(), file.link.as_deref(), &mut made) {
            roll_back(disk, root, fence, &record, &made);
            return Err(error);
        }
        if let Some(hook) = stop {
            hook.after_item(written);
        }
    }
    write_record(disk, root, &BatchRecord { state: BatchState::Done, ..record })?;
    Ok(outcome)
}

fn roll_back(disk: &dyn Disk, root: &Path, fence: Fence<'_>, record: &BatchRecord, made: &[PathBuf]) {
    if restore_record(disk, root, fence, record, false).is_err() {
        return;
    }
    remove_made_folders(disk, made);
    if let Ok(path) = record_path(root, &record.batch_id) {
        let _ = delete_file_within_on(disk, root, None, &path);
    }
}
