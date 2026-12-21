use super::memory_disk_resolve_in::resolve_in;
use super::MemoryDisk;
use std::io;
use std::path::{Path, PathBuf};

impl MemoryDisk {
    pub(super) fn resolve(&self, path: &Path) -> io::Result<PathBuf> {
        resolve_in(&self.nodes.borrow(), path)
    }
}
