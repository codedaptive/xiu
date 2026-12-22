use super::classify::classify;
use crate::disk::{Disk, EntryKind};
use crate::FilesError;
use std::path::Path;

pub(crate) fn read_regular(
    disk: &dyn Disk, location: &Path, named: &Path,
) -> Result<Option<Vec<u8>>, FilesError> {
    if disk.metadata(location).is_ok_and(|entry| entry.kind == EntryKind::Other) {
        return Err(FilesError::refused(named, "is not a regular file"));
    }
    classify(named, disk.read(location))
}
