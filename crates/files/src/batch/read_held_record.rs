use super::batches_folder;
use crate::disk::RealDisk;
use crate::record::{read_record, BatchRecord};
use crate::write::is_link::is_link;
use crate::write::rekey_error::rekey_error;
use crate::FilesError;
use std::path::Path;

pub(crate) fn read_held_record(root: &Path, written: &Path) -> Result<Option<BatchRecord>, FilesError> {
    let refused = |reason: &str| FilesError::refused(written, reason);
    let Some(name) = written.file_name() else {
        return Err(refused("names no batch record"));
    };
    let held = batches_folder(root)?.join(name);
    if is_link(&RealDisk, &held) {
        return Err(refused("is a symlink; a batch record is never followed"));
    }
    read_record(&held).map_err(|error| rekey_error(written, error))
}
