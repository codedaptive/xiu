use crate::disk::{Disk, EntryKind};
use std::io::{self, ErrorKind};
use std::path::Path;

pub(crate) fn found_at(disk: &dyn Disk, location: &Path) -> io::Result<Option<bool>> {
    match disk.symlink_metadata(location) {
        Ok(entry) => Ok(Some(entry.kind == EntryKind::Dir)),
        Err(source) if source.kind() == ErrorKind::NotFound => Ok(None),
        Err(source) => Err(source),
    }
}
