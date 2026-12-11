//! read_held_record: a batch record read from the `.xiu/batches` batches_folder resolves, named at its as-written path.

use super::batches_folder;
use crate::record::{read_record, BatchRecord};
use crate::walls::Fence;
use crate::FilesError;
use std::path::Path;

/// `written` is the record's as-written path, `root/.xiu/batches/<name>.json`. Without a fence (the deprecated
/// unfenced forms) it is read as given. With a fence the record is read from the folder batches_folder resolves and
/// held to the root (a refusal there is returned as is); a record file that is itself a symlink is Refused, never
/// followed. Every error from the read names `written`. None when there is no record.
pub(crate) fn read_held_record(
    root: &Path,
    fence: Option<Fence<'_>>,
    written: &Path,
) -> Result<Option<BatchRecord>, FilesError> {
    if fence.is_none() {
        return read_record(written);
    }
    let refused = |reason: &str| FilesError::Refused { path: written.to_path_buf(), reason: reason.to_string() };
    let Some(name) = written.file_name() else {
        return Err(refused("names no batch record"));
    };
    let held = batches_folder(root, fence)?.join(name);
    // A missing file, or one symlink_metadata cannot read, is left to read_record to answer.
    if std::fs::symlink_metadata(&held).is_ok_and(|metadata| metadata.file_type().is_symlink()) {
        return Err(refused("is a symlink; a batch record is never followed"));
    }
    read_record(&held).map_err(|error| match error {
        FilesError::Refused { reason, .. } => FilesError::Refused { path: written.to_path_buf(), reason },
        FilesError::Disk { action, source, .. } => FilesError::Disk { path: written.to_path_buf(), action, source },
        other => other,
    })
}
