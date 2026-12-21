use super::memory_disk_node::MemoryDiskNode as Node;
use super::memory_disk_search::search;
use super::memory_disk_tree::Tree;
use std::io::{self, ErrorKind};
use std::path::{Component, Path, PathBuf};

pub(super) fn walk(nodes: &Tree, mut here: PathBuf, path: &Path, remaining: &mut u8) -> io::Result<PathBuf> {
    for part in path.components() {
        match part {
            Component::RootDir => here = PathBuf::from("/"),
            Component::CurDir => continue,
            Component::Prefix(_) => return Err(ErrorKind::InvalidInput.into()),
            Component::ParentDir => {
                search(nodes, &here)?;
                here.pop();
            }
            Component::Normal(name) => {
                search(nodes, &here)?;
                here.push(name);
                if let Node::Symlink { text } = nodes.get(&here).ok_or(ErrorKind::NotFound)? {
                    *remaining = remaining.checked_sub(1).ok_or_else(|| io::Error::other("link loop"))?;
                    here.pop();
                    here = walk(nodes, here, text, remaining)?;
                }
            }
        }
    }
    Ok(here)
}
