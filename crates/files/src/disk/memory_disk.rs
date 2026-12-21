use super::memory_disk_node::MemoryDiskNode as Node;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::path::PathBuf;

pub(super) type Tree = BTreeMap<PathBuf, Node>;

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
