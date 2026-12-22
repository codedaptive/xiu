use super::{matching_done_record, read_held_record};
use crate::disk::Disk;
use crate::record::{record_path, BatchRecord, Side};
use crate::walls::Fence;
use crate::FilesError;
use std::path::Path;

pub(crate) fn done_record_checked(
    disk: &dyn Disk,
    root: &Path,
    fence: Fence<'_>,
    batch_id: &str,
    check: impl FnOnce(&[Side]) -> Result<(), FilesError>,
) -> Result<Option<BatchRecord>, FilesError> {
    let Some(record) = read_held_record(disk, root, &record_path(root, batch_id)?)? else {
        return Ok(None);
    };
    matching_done_record(disk, root, fence, record, check)
}
