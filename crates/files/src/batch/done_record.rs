//! done_record: the finished batch record an undo reads; an unknown id or a pending batch is refused.

use crate::record::{read_record, record_path, BatchRecord, BatchState};
use crate::FilesError;
use std::path::Path;

pub(crate) fn done_record(root: &Path, batch_id: &str) -> Result<BatchRecord, FilesError> {
    let path = record_path(root, batch_id)?;
    let refused = |reason: &str| FilesError::Refused { path: path.clone(), reason: reason.to_string() };
    match read_record(&path)? {
        None => Err(refused("no batch record")),
        Some(record) if record.state == BatchState::Pending => {
            Err(refused("the batch is pending; the next call recovers it"))
        }
        Some(record) => Ok(record),
    }
}
