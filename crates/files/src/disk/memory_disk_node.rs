use super::{DiskEntry, EntryKind};
use std::path::PathBuf;

#[derive(Clone, Debug)]
pub(super) enum MemoryDiskNode {
    File { bytes: Vec<u8>, mode: u32 },
    Dir { mode: u32 },
    Symlink { text: PathBuf },
}

impl MemoryDiskNode {
    pub(super) fn entry(&self) -> DiskEntry {
        let (kind, mode) = match self {
            Self::File { mode, .. } => (EntryKind::File, *mode),
            Self::Dir { mode } => (EntryKind::Dir, *mode),
            Self::Symlink { .. } => (EntryKind::Symlink, 0o777),
        };
        DiskEntry { kind, mode }
    }
}
