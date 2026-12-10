//! record_path: where a batch's record lives, `root/.xiu/batches/<batch_id>.json`, for a well-formed id only.

use crate::FilesError;
use std::path::{Path, PathBuf};

/// An id that is not 64 lowercase hex characters (a batch id is a SHA-256) is refused, so a caller's id can never
/// name a path outside `.xiu/batches`.
pub(crate) fn record_path(root: &Path, batch_id: &str) -> Result<PathBuf, FilesError> {
    let path = root.join(".xiu").join("batches").join(format!("{batch_id}.json"));
    let well_formed = batch_id.len() == 64 && batch_id.bytes().all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f'));
    if well_formed {
        Ok(path)
    } else {
        Err(FilesError::Refused { path, reason: "no batch record".to_string() })
    }
}
