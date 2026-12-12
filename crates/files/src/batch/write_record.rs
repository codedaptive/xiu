//! write_record: save a batch record whole at `.xiu/batches/<batch_id>.json`, making `.xiu` git-ignored first.

use super::batches_folder;
use crate::record::{record_path, BatchRecord};
use crate::{create_atomic_within, write_atomic_within, FilesError};
use std::path::Path;

/// `.xiu/batches` is resolved and held to the root (not to the zone walls) before anything is created, so a `.xiu`
/// link out of the root is refused with nothing made outside it; the record and `.gitignore` then go through the
/// `_within` forms with no walls, as the batch's own bookkeeping.
pub(crate) fn write_record(root: &Path, record: &BatchRecord) -> Result<(), FilesError> {
    let path = record_path(root, &record.batch_id)?;
    // JSON has no form for a path that is not UTF-8, the one thing that stops a record serialising.
    let json = serde_json::to_vec_pretty(record).map_err(|_| FilesError::Refused {
        path: path.clone(),
        reason: "a path in the batch is not valid UTF-8".to_string(),
    })?;
    std::fs::create_dir_all(batches_folder(root)?).map_err(|source| FilesError::Disk {
        path: path.clone(),
        action: "create the folder for",
        source,
    })?;
    // A `.gitignore` that is already there is left as it is.
    match create_atomic_within(root, None, &root.join(".xiu").join(".gitignore"), b"*\n") {
        Ok(()) | Err(FilesError::Exists { .. }) => {}
        Err(error) => return Err(error),
    }
    write_atomic_within(root, None, &path, &json)
}
