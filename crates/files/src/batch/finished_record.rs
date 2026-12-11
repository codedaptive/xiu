//! finished_record: a batch's done record, while every path it changed still holds what the batch left there, each
//! path read where a fence lets it be read.

use super::read_held_record;
use crate::record::{record_path, record_sides, side_hash, BatchRecord, BatchState};
use crate::walls::Fence;
use crate::FilesError;
use std::path::Path;

pub(crate) fn finished_record(
    root: &Path,
    fence: Fence<'_>,
    batch_id: &str,
) -> Result<Option<BatchRecord>, FilesError> {
    let Some(record) = read_held_record(root, &record_path(root, batch_id)?)? else {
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
