use super::memory_disk_resolve::walk;
use super::memory_disk_search::search;
use super::memory_disk_tree::Tree;
use std::io;
use std::path::{Component, Path, PathBuf};

pub(super) fn location_in(nodes: &Tree, path: &Path) -> io::Result<PathBuf> {
    let resolve = |path: &Path| walk(nodes, PathBuf::from("/"), path, &mut 40);
    let mut components = path.components();
    let Some(Component::Normal(name)) = components.next_back() else {
        return resolve(path);
    };
    let parent = resolve(components.as_path())?;
    search(nodes, &parent)?;
    Ok(parent.join(name))
}
