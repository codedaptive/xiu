use super::read_held_record;
use crate::disk::Disk;
use crate::record::{record_path, BatchRecord, BatchState};
use crate::{FilesError, RefusedWhy};
use std::path::Path;

pub(crate) fn done_record(disk: &dyn Disk, root: &Path, batch_id: &str) -> Result<BatchRecord, FilesError> {
    let path = record_path(root, batch_id)?;
    let refused = |reason: &str| FilesError::refused_as(&path, reason, RefusedWhy::Record);
    match read_held_record(disk, root, &path)? {
        None => Err(refused("no batch record")),
        Some(record) if record.state == BatchState::Pending => {
            Err(refused("the batch is pending; the next call recovers it"))
        }
        Some(record) => Ok(record),
    }
}
