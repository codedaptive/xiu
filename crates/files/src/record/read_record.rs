use super::BatchRecord;
use crate::disk::Disk;
use crate::{read_current, FilesError, RefusedWhy};
use std::path::Path;

pub(crate) fn read_record(disk: &dyn Disk, path: &Path) -> Result<Option<BatchRecord>, FilesError> {
    let Some(bytes) = read_current(disk, path)? else {
        return Ok(None);
    };
    serde_json::from_slice(&bytes).map(Some)
        .map_err(|_| FilesError::refused_as(path, "unreadable batch record", RefusedWhy::Record))
}
