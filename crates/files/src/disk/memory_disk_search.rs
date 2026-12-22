use super::memory_disk_node::MemoryDiskNode as Node;
use super::memory_disk_tree::Tree;
use std::io::{self, ErrorKind};
use std::path::Path;

pub(super) fn search(nodes: &Tree, folder: &Path) -> io::Result<()> {
    match nodes.get(folder) {
        Some(Node::Dir { mode }) if mode & 0o100 != 0 => Ok(()),
        Some(Node::Dir { .. }) => Err(ErrorKind::PermissionDenied.into()),
        Some(_) => Err(ErrorKind::NotADirectory.into()),
        None => Err(ErrorKind::NotFound.into()),
    }
}
