use super::memory_disk_node::MemoryDiskNode as Node;
use super::memory_disk_put::put;
use super::MemoryDisk;
use std::io;
use std::path::Path;

impl MemoryDisk {
    pub(super) fn insert(&self, path: &Path, node: Node) -> io::Result<()> {
        let location = self.location(path)?;
        put(&mut self.nodes.borrow_mut(), location, node)
    }
}
