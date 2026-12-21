use super::memory_disk_location_in::location_in;
use super::MemoryDisk;
use std::io;
use std::path::{Path, PathBuf};

impl MemoryDisk {
    pub(super) fn location(&self, path: &Path) -> io::Result<PathBuf> {
        location_in(&self.nodes.borrow(), path)
    }
}
