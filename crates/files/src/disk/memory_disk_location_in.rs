use super::memory_disk_resolve_in::resolve_in;
use super::memory_disk_search::search;
use super::memory_disk_tree::Tree;
use std::io;
use std::path::{Component, Path, PathBuf};

pub(super) fn location_in(nodes: &Tree, path: &Path) -> io::Result<PathBuf> {
    let mut components = path.components();
    let Some(Component::Normal(name)) = components.next_back() else {
        return resolve_in(nodes, path);
    };
    let parent = resolve_in(nodes, components.as_path())?;
    search(nodes, &parent)?;
    Ok(parent.join(name))
}
