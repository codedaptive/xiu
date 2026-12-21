use super::memory_disk_search::search;
use std::io;
use std::path::{Component, Path, PathBuf};
use super::MemoryDisk;

impl MemoryDisk {
    pub(super) fn location(&self, path: &Path) -> io::Result<PathBuf> {
        let mut components = path.components();
        let Some(Component::Normal(name)) = components.next_back() else {
            return self.resolve(path);
        };
        let parent = self.resolve(components.as_path())?;
        search(&self.nodes.borrow(), &parent)?;
        Ok(parent.join(name))
    }
}
