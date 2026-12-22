use crate::disk::{DiskEntry, EntryKind};
use crate::FilesError;
use std::path::Path;

pub(crate) fn refuse_other_entry(path: &Path, entry: &DiskEntry) -> Result<(), FilesError> {
    if entry.kind == EntryKind::Other {
        return Err(FilesError::refused(path, "is not a regular file"));
    }
    Ok(())
}
