use super::memory_disk_has_children::has_children;
use super::memory_disk_node::MemoryDiskNode as Node;
use super::memory_disk_tree::Tree;
use std::io::{self, ErrorKind};
use std::path::Path;

pub(super) fn rename_check(nodes: &Tree, source: &Path, destination: &Path) -> io::Result<bool> {
    let node = nodes.get(source).ok_or(ErrorKind::NotFound)?;
    if source == destination {
        return Ok(false);
    }
    let folder = matches!(node, Node::Dir { .. });
    let target = nodes.get(destination);
    let onto_folder = matches!(target, Some(Node::Dir { .. }));
    if onto_folder && (!folder || has_children(nodes, destination)) {
        return Err(ErrorKind::IsADirectory.into());
    }
    if folder && (destination.starts_with(source) || (target.is_some() && !onto_folder)) {
        return Err(ErrorKind::InvalidInput.into());
    }
    Ok(true)
}
