//! read_held_record: a batch record read from the `.xiu/batches` batches_folder resolves, named at its as-written path.

use super::batches_folder;
use crate::record::{read_record, BatchRecord};
use crate::FilesError;
use std::path::Path;

pub(crate) fn read_held_record(root: &Path, written: &Path) -> Result<Option<BatchRecord>, FilesError> {
    let refused = |reason: &str| FilesError::refused(written, reason);
    let Some(name) = written.file_name() else {
        return Err(refused("names no batch record"));
    };
    let held = batches_folder(root)?.join(name);
    if std::fs::symlink_metadata(&held).is_ok_and(|metadata| metadata.file_type().is_symlink()) {
        return Err(refused("is a symlink; a batch record is never followed"));
    }
    read_record(&held).map_err(|error| match error {
        FilesError::Refused { reason, .. } => FilesError::refused(written, reason),
        FilesError::Disk { action, source, .. } => FilesError::Disk { path: written.to_path_buf(), action, source },
        other => other,
    })
}
