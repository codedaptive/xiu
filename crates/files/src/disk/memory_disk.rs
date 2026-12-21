use super::memory_disk_node::MemoryDiskNode as Node;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::collections::btree_map::Entry;
use std::io::{self, ErrorKind};
use std::path::{Component, Path, PathBuf};

type Tree = BTreeMap<PathBuf, Node>;

#[derive(Debug)]
pub(crate) struct MemoryDisk {
    pub(super) nodes: RefCell<Tree>,
}

impl MemoryDisk {
    pub(crate) fn new() -> Self {
        Self {
            nodes: RefCell::new(Tree::from([(PathBuf::from("/"), Node::Dir { mode: 0o755 })])),
        }
    }

    pub(super) fn resolve(&self, path: &Path) -> io::Result<PathBuf> {
        walk(&self.nodes.borrow(), PathBuf::from("/"), path, &mut 40)
    }

    pub(super) fn location(&self, path: &Path) -> io::Result<PathBuf> {
        let mut components = path.components();
        let Some(Component::Normal(name)) = components.next_back() else {
            return self.resolve(path);
        };
        let parent = self.resolve(components.as_path())?;
        search(&self.nodes.borrow(), &parent)?;
        Ok(parent.join(name))
    }

    pub(super) fn node(&self, location: &Path) -> io::Result<std::cell::Ref<'_, Node>> {
        std::cell::Ref::filter_map(self.nodes.borrow(), |nodes| nodes.get(location))
            .map_err(|_| ErrorKind::NotFound.into())
    }

    pub(super) fn insert(&self, path: &Path, node: Node) -> io::Result<()> {
        let location = self.location(path)?;
        match self.nodes.borrow_mut().entry(location) {
            Entry::Occupied(_) => Err(ErrorKind::AlreadyExists.into()),
            Entry::Vacant(slot) => {
                slot.insert(node);
                Ok(())
            }
        }
    }
}

fn search(nodes: &Tree, folder: &Path) -> io::Result<()> {
    match nodes.get(folder) {
        Some(Node::Dir { mode }) if mode & 0o100 != 0 => Ok(()),
        Some(Node::Dir { .. }) => Err(ErrorKind::PermissionDenied.into()),
        Some(_) => Err(ErrorKind::NotADirectory.into()),
        None => Err(ErrorKind::NotFound.into()),
    }
}

fn walk(nodes: &Tree, mut here: PathBuf, path: &Path, remaining: &mut u8) -> io::Result<PathBuf> {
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
