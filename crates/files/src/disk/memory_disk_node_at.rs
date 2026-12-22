use super::memory_disk_node::MemoryDiskNode as Node;
use std::io::{self, ErrorKind};
use std::path::Path;
use super::MemoryDisk;

impl MemoryDisk {
    pub(super) fn node_at(&self, location: &Path) -> io::Result<std::cell::Ref<'_, Node>> {
        std::cell::Ref::filter_map(self.nodes.borrow(), |nodes| nodes.get(location))
            .map_err(|_| ErrorKind::NotFound.into())
    }
}
