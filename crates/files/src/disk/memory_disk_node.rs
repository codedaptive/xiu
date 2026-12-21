use super::memory_disk_file_body::MemoryDiskFileBody as FileBody;
use super::{DiskEntry, EntryKind};
use std::path::PathBuf;
use std::rc::Rc;

#[derive(Clone, Debug)]
pub(super) enum MemoryDiskNode {
    File(Rc<FileBody>),
    Dir { mode: u32 },
    Symlink { text: PathBuf },
}

impl MemoryDiskNode {
    pub(super) fn entry(&self) -> DiskEntry {
        let (kind, mode) = match self {
            Self::File(body) => (EntryKind::File, body.mode.get()),
            Self::Dir { mode } => (EntryKind::Dir, *mode),
            Self::Symlink { .. } => (EntryKind::Symlink, 0o777),
        };
        DiskEntry { kind, mode }
    }
}
