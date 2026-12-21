use super::{matching_done_record, read_held_record, resolve_sides};
use crate::disk::Disk;
use crate::record::{record_path, BatchRecord};
use crate::walls::Fence;
use crate::FilesError;
use std::path::Path;

pub(crate) fn done_record_within(
    disk: &dyn Disk,
    root: &Path,
    fence: Fence<'_>,
    batch_id: &str,
) -> Result<Option<BatchRecord>, FilesError> {
    let Some(record) = read_held_record(disk, root, &record_path(root, batch_id)?)? else {
        return Ok(None);
    };
    matching_done_record(disk, root, fence, record, |sides| resolve_sides(disk, root, fence.walls, sides))
}
