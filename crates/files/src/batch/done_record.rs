use super::read_held_record;
use crate::disk::Disk;
use crate::record::{record_path, BatchRecord, BatchState};
use crate::FilesError;
use std::path::Path;

pub(crate) fn done_record(disk: &dyn Disk, root: &Path, batch_id: &str) -> Result<BatchRecord, FilesError> {
    let path = record_path(root, batch_id)?;
    let refused = |reason: &str| FilesError::refused(&path, reason);
    match read_held_record(disk, root, &path)? {
        None => Err(refused("no batch record")),
        Some(record) if record.state == BatchState::Pending => {
            Err(refused("the batch is pending; the next call recovers it"))
        }
        Some(record) => Ok(record),
    }
}
