//! write_record: save a batch record whole at `.xiu/batches/<batch_id>.json`, making `.xiu` git-ignored first.

use crate::record::{record_path, BatchRecord};
use crate::{create_atomic, write_atomic, FilesError};
use std::path::Path;

pub(crate) fn write_record(root: &Path, record: &BatchRecord) -> Result<(), FilesError> {
    let path = record_path(root, &record.batch_id)?;
    // JSON has no form for a path that is not UTF-8, the one thing that stops a record serialising.
    let json = serde_json::to_vec_pretty(record).map_err(|_| FilesError::Refused {
        path: path.clone(),
        reason: "a path in the batch is not valid UTF-8".to_string(),
    })?;
    let xiu = root.join(".xiu");
    std::fs::create_dir_all(xiu.join("batches")).map_err(|source| FilesError::Disk {
        path: path.clone(),
        action: "create the folder for",
        source,
    })?;
    // create_atomic leaves a `.gitignore` that is already there as it is.
    match create_atomic(&xiu.join(".gitignore"), b"*\n") {
        Ok(()) | Err(FilesError::Exists { .. }) => {}
        Err(error) => return Err(error),
    }
    write_atomic(&path, &json)
}
