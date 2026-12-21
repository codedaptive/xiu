use super::memory_disk_node::MemoryDiskNode as Node;
use std::collections::btree_map::Entry;
use std::io::{self, ErrorKind};
use std::path::Path;
use super::MemoryDisk;

impl MemoryDisk {
    pub(super) fn insert(&self, path: &Path, node: Node) -> io::Result<()> {
        let location = self.location(path)?;
        match self.nodes.borrow_mut().entry(location) {
            Entry::Occupied(_) => Err(ErrorKind::AlreadyExists.into()),
            Entry::Vacant(slot) => {
                slot.insert(node);
                Ok(())
            }
        }
    }
}
