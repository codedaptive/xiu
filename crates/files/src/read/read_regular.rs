use super::classify::classify;
use crate::disk::refuse_other_entry::refuse_other_entry;
use crate::disk::Disk;
use crate::FilesError;
use std::path::Path;

pub(crate) fn read_regular(
    disk: &dyn Disk, location: &Path, named: &Path,
) -> Result<Option<Vec<u8>>, FilesError> {
    if let Ok(entry) = disk.metadata(location) {
        refuse_other_entry(named, &entry)?;
    }
    classify(named, disk.read(location))
}
