//! read_record: the batch record at a path, None when there is no file there.

use super::BatchRecord;
use crate::FilesError;
use std::io::ErrorKind;
use std::path::Path;

pub(crate) fn read_record(path: &Path) -> Result<Option<BatchRecord>, FilesError> {
    let bytes = match std::fs::read(path) {
        Ok(bytes) => bytes,
        Err(source) if source.kind() == ErrorKind::NotFound => return Ok(None),
        Err(source) => return Err(FilesError::Disk { path: path.to_path_buf(), action: "read", source }),
    };
    serde_json::from_slice(&bytes).map(Some).map_err(|_| FilesError::Refused {
        path: path.to_path_buf(),
        reason: "unreadable batch record".to_string(),
    })
}
