use super::batches_folder;
use crate::disk::is_link::is_link;
use crate::disk::Disk;
use crate::record::{read_record, BatchRecord};
use crate::write::rekey_error::rekey_error;
use crate::{FilesError, RefusedWhy};
use std::path::Path;

pub(crate) fn read_held_record(
    disk: &dyn Disk,
    root: &Path,
    written: &Path,
) -> Result<Option<BatchRecord>, FilesError> {
    let refused = |reason: &str| FilesError::refused_as(written, reason, RefusedWhy::Record);
    let Some(name) = written.file_name() else {
        return Err(refused("names no batch record"));
    };
    let held = batches_folder(disk, root)?.join(name);
    if is_link(disk, &held) {
        return Err(refused("is a symlink; a batch record is never followed"));
    }
    read_record(disk, &held).map_err(|error| rekey_error(written, error))
}
