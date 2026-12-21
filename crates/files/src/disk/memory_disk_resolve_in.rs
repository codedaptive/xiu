use super::memory_disk_tree::Tree;
use super::memory_disk_walk::walk;
use std::io;
use std::path::{Path, PathBuf};

pub(super) fn resolve_in(nodes: &Tree, path: &Path) -> io::Result<PathBuf> {
    walk(nodes, PathBuf::from("/"), path, &mut 40)
}
