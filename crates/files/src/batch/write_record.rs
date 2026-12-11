//! write_record: save a batch record whole at `.xiu/batches/<batch_id>.json`, making `.xiu` git-ignored first.

use crate::record::{record_path, BatchRecord};
use crate::walls::Fence;
use crate::{create_atomic, create_atomic_within, write_atomic, write_atomic_within, FilesError};
use std::path::Path;

/// With a fence the record and `.gitignore` go through the `_within` forms with no walls: they are the batch's own
/// bookkeeping under `.xiu`, held to the root but not to the zone walls. Without one they are written as given.
pub(crate) fn write_record(root: &Path, fence: Option<Fence<'_>>, record: &BatchRecord) -> Result<(), FilesError> {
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
    let gitignore = xiu.join(".gitignore");
    let created = match fence {
        Some(_) => create_atomic_within(root, None, &gitignore, b"*\n"),
        None => create_atomic(&gitignore, b"*\n"),
    };
    // A `.gitignore` that is already there is left as it is.
    match created {
        Ok(()) | Err(FilesError::Exists { .. }) => {}
        Err(error) => return Err(error),
    }
    match fence {
        Some(_) => write_atomic_within(root, None, &path, &json),
        None => write_atomic(&path, &json),
    }
}
