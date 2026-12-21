use super::memory_disk_node::MemoryDiskNode as Node;
use super::memory_disk_tree::Tree;
use std::cell::RefCell;
use std::path::PathBuf;

#[derive(Debug)]
pub struct MemoryDisk {
    pub(super) nodes: RefCell<Tree>,
}

impl MemoryDisk {
    pub fn new() -> Self {
        Self {
            nodes: RefCell::new(Tree::from([(PathBuf::from("/"), Node::Dir { mode: 0o755 })])),
        }
    }
}
