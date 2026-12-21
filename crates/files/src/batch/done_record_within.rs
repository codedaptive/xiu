use super::{read_held_record, resolve_sides};
use crate::disk::Disk;
use crate::record::{record_path, record_sides, side_hash, BatchRecord, BatchState};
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
    if record.state != BatchState::Done {
        return Ok(None);
    }
    let sides = record_sides(&record)?;
    resolve_sides(disk, root, fence.walls, &sides)?;
    for side in &sides {
        if side_hash(disk, root, fence, side)? != side.new_hash {
            return Ok(None);
        }
    }
    Ok(Some(record))
}
