//! done_record: the finished batch record an undo reads; an unknown id or a pending batch is refused.

use super::read_held_record;
use crate::record::{record_path, BatchRecord, BatchState};
use crate::walls::Fence;
use crate::FilesError;
use std::path::Path;

/// The record is read through read_held_record: with a fence from `.xiu/batches` held to the root, a link out of it
/// is Refused; without one at `record_path` as written. A refusal about the record names the as-written path.
pub(crate) fn done_record(root: &Path, fence: Option<Fence<'_>>, batch_id: &str) -> Result<BatchRecord, FilesError> {
    let path = record_path(root, batch_id)?;
    let refused = |reason: &str| FilesError::Refused { path: path.clone(), reason: reason.to_string() };
    match read_held_record(root, fence, &path)? {
        None => Err(refused("no batch record")),
        Some(record) if record.state == BatchState::Pending => {
            Err(refused("the batch is pending; the next call recovers it"))
        }
        Some(record) => Ok(record),
    }
}
