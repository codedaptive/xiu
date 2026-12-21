use super::batches_folder;
use crate::disk::Disk;
use crate::record::{record_path, BatchRecord};
use crate::write::{create_atomic_within_on, write_atomic_within_on};
use crate::FilesError;
use std::path::Path;

pub(crate) fn write_record(disk: &dyn Disk, root: &Path, record: &BatchRecord) -> Result<(), FilesError> {
    let path = record_path(root, &record.batch_id)?;
    let json = serde_json::to_vec_pretty(record).map_err(|_| FilesError::Refused {
        path: path.clone(),
        reason: "a path in the batch is not valid UTF-8".to_string(),
    })?;
    disk.create_dir_all(&batches_folder(disk, root)?).map_err(|source| FilesError::Disk {
        path: path.clone(),
        action: "create the folder for",
        source,
    })?;
    match create_atomic_within_on(disk, root, None, &root.join(".xiu").join(".gitignore"), b"*\n") {
        Ok(()) | Err(FilesError::Exists { .. }) => {}
        Err(error) => return Err(error),
    }
    write_atomic_within_on(disk, root, None, &path, &json)
}
