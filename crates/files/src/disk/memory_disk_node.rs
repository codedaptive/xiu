use super::memory_disk_file_body::MemoryDiskFileBody as FileBody;
use super::{DiskEntry, EntryKind};
use std::path::PathBuf;
use std::rc::Rc;

#[derive(Clone, Debug)]
pub(super) enum MemoryDiskNode {
    File(Rc<FileBody>),
    Dir { mode: u32 },
    Symlink { text: PathBuf },
    Other,
}

impl MemoryDiskNode {
    pub(super) fn entry(&self) -> DiskEntry {
        let (kind, mode, len) = match self {
            Self::File(body) => (EntryKind::File, body.mode.get(), body.bytes.borrow().len() as u64),
            Self::Dir { mode } => (EntryKind::Dir, *mode, 0),
            Self::Symlink { .. } => (EntryKind::Symlink, 0o777, 0),
            Self::Other => (EntryKind::Other, 0o644, 0),
        };
        DiskEntry { kind, mode, len }
    }
}
