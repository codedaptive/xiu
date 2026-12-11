//! finished_record: a batch's done record, while every path it changed still holds what the batch left there, each
//! path read where a fence lets it be read.

use super::read_held_record;
use crate::record::{current_hash, record_path, record_sides, side_hash, BatchRecord, BatchState};
use crate::walls::Fence;
use crate::write::resolve_target::resolve_target;
use crate::FilesError;
use std::path::Path;

/// None when the batch has no record, its record is not done, or a path it changed holds something else now. The
/// record is read through read_held_record: with a fence from `.xiu/batches` held to the root, a link out of it
/// is Refused; without one at `record_path` as written. With a fence each side is resolved through its link and
/// held to the root and walls before it is hashed, and a refusal, a dangling link included, is returned; without
/// one each side is hashed at its path as written.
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
        let found = match fence {
            Some(Fence { walls }) if !side.link_hashed => current_hash(&resolve_target(root, walls, &side.path, true)?)?,
            _ => side_hash(root, &side)?,
        };
        if found != side.new_hash {
            return Ok(None);
        }
    }
    Ok(Some(record))
}
