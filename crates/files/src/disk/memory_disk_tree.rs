use super::memory_disk_node::MemoryDiskNode as Node;
use std::collections::BTreeMap;
use std::path::PathBuf;

pub(super) type Tree = BTreeMap<PathBuf, Node>;
