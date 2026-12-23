use super::memory_disk_node::MemoryDiskNode as Node;
use super::MemoryDisk;
use std::io;
use std::path::Path;

impl MemoryDisk {
    pub fn create_other(&self, path: &Path) -> io::Result<()> {
        self.insert(path, Node::Other)
    }
}
