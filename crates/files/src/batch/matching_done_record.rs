use crate::disk::Disk;
use crate::record::{record_sides, side_hash, BatchRecord, BatchState, Side};
use crate::walls::Fence;
use crate::FilesError;
use std::path::Path;

pub(crate) fn matching_done_record(
    disk: &dyn Disk,
    root: &Path,
    fence: Fence<'_>,
    record: BatchRecord,
    check: impl FnOnce(&[Side]) -> Result<(), FilesError>,
) -> Result<Option<BatchRecord>, FilesError> {
    if record.state != BatchState::Done {
        return Ok(None);
    }
    let sides = record_sides(&record)?;
    check(&sides)?;
    for side in &sides {
        if side_hash(disk, root, fence, side)? != side.new_hash {
            return Ok(None);
        }
    }
    Ok(Some(record))
}
