use crate::disk::{DiskEntry, EntryKind};
use crate::{FilesError, RefusedWhy};
use std::path::Path;

pub(crate) fn refuse_other_entry(path: &Path, entry: &DiskEntry) -> Result<(), FilesError> {
    if entry.kind == EntryKind::Other {
        return Err(FilesError::refused_as(path, "is not a regular file", RefusedWhy::NotRegularFile));
    }
    Ok(())
}
