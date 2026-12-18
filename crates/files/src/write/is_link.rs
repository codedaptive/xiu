use crate::disk::{Disk, EntryKind};
use std::path::Path;

pub(crate) fn is_link(disk: &dyn Disk, path: &Path) -> bool {
    disk.symlink_metadata(path).is_ok_and(|entry| entry.kind == EntryKind::Symlink)
}
