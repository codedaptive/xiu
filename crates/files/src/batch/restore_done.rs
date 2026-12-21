use super::{done_record, BatchOutcome};
use crate::disk::Disk;
use crate::record::restore_record;
use crate::walls::Fence;
use crate::FilesError;
use std::path::Path;

pub(crate) fn restore_done(
    disk: &dyn Disk,
    root: &Path,
    fence: Fence<'_>,
    batch_id: &str,
    dry_run: bool,
) -> Result<BatchOutcome, FilesError> {
    let record = done_record(disk, root, batch_id)?;
    let files = restore_record(disk, root, fence, &record, dry_run)?;
    Ok(BatchOutcome { batch_id: record.batch_id, already_done: files.is_empty(), files })
}
