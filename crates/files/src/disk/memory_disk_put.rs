use super::memory_disk_node::MemoryDiskNode as Node;
use super::memory_disk_tree::Tree;
use std::collections::btree_map::Entry;
use std::io::{self, ErrorKind};
use std::path::PathBuf;

pub(super) fn put(nodes: &mut Tree, location: PathBuf, node: Node) -> io::Result<()> {
    match nodes.entry(location) {
        Entry::Occupied(_) => Err(ErrorKind::AlreadyExists.into()),
        Entry::Vacant(slot) => {
            slot.insert(node);
            Ok(())
        }
    }
}
