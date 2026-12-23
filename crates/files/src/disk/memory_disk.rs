use super::memory_disk_node::MemoryDiskNode as Node;
use super::memory_disk_tree::Tree;
use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};
use std::io;
use std::path::PathBuf;

#[derive(Debug)]
pub struct MemoryDisk {
    pub(super) nodes: RefCell<Tree>,
    pub(super) other_at_read: RefCell<BTreeSet<PathBuf>>,
    pub(super) read_faults: RefCell<BTreeMap<PathBuf, io::ErrorKind>>,
}

impl MemoryDisk {
    pub fn new() -> Self {
        Self {
            other_at_read: RefCell::new(BTreeSet::new()),
            read_faults: RefCell::new(BTreeMap::new()),
            nodes: RefCell::new(Tree::from([(PathBuf::from("/"), Node::Dir { mode: 0o755 })])),
        }
    }
}
