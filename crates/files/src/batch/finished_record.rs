//! finished_record: a batch's done record, while every path it changed still holds what the batch left there, each
//! path read where a fence lets it be read.

use super::read_held_record;
use crate::record::{record_path, record_sides, side_hash, BatchRecord, BatchState};
use crate::walls::Fence;
use crate::FilesError;
use std::path::Path;

/// None when the batch has no record, its record is not done, or a path it changed holds something else now. The
/// record is read through read_held_record: with a fence from `.xiu/batches` held to the root, a link out of it
/// is Refused; without one at `record_path` as written. Each side is observed through side_hash with the fence, and
/// a refusal, a file side's dangling link under a fence included, is returned; a link side that now
/// holds a regular file matches nothing, so the batch is not a repeat.
pub(crate) fn finished_record(
    root: &Path,
    fence: Option<Fence<'_>>,
    batch_id: &str,
) -> Result<Option<BatchRecord>, FilesError> {
    let Some(record) = read_held_record(root, fence, &record_path(root, batch_id)?)? else {
        return Ok(None);
    };
    if record.state != BatchState::Done {
        return Ok(None);
    }
    for side in record_sides(&record)? {
        if side_hash(root, fence, &side)? != side.new_hash {
            return Ok(None);
        }
    }
    Ok(Some(record))
}
