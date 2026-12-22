use super::memory_disk_tree::Tree;
use std::path::Path;

pub(super) fn has_children(nodes: &Tree, folder: &Path) -> bool {
    nodes.keys().any(|key| key.parent() == Some(folder))
}
