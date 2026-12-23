use super::memory_disk_file_body::MemoryDiskFileBody as FileBody;
use super::memory_disk_has_children::has_children;
use super::memory_disk_node::MemoryDiskNode as Node;
use super::memory_disk_rename_check::rename_check;
use super::{Disk, DiskEntry, EntryKind, MemoryDisk};
use std::cell::{Cell, RefCell};
use std::ffi::OsString;
use std::io::{self, ErrorKind};
use std::path::{Path, PathBuf};
use std::rc::Rc;

impl Disk for MemoryDisk {
    fn read(&self, path: &Path) -> io::Result<Vec<u8>> {
        if let Some(kind) = self.read_faults.borrow().get(path) {
            return Err((*kind).into());
        }
        match &*self.node_at(&self.resolve(path)?)? {
            Node::File(body) => Ok(body.bytes.borrow().clone()),
            Node::Other => Err(ErrorKind::InvalidInput.into()),
            Node::Dir { .. } | Node::Symlink { .. } => Err(ErrorKind::IsADirectory.into()),
        }
    }

    fn read_link(&self, path: &Path) -> io::Result<PathBuf> {
        match &*self.node_at(&self.location(path)?)? {
            Node::Symlink { text } => Ok(text.clone()),
            _ => Err(ErrorKind::InvalidInput.into()),
        }
    }

    fn symlink_metadata(&self, path: &Path) -> io::Result<DiskEntry> {
        Ok(self.node_at(&self.location(path)?)?.entry())
    }

    fn metadata(&self, path: &Path) -> io::Result<DiskEntry> {
        let mut entry = self.node_at(&self.resolve(path)?)?.entry();
        if self.other_at_read.borrow().contains(path) {
            entry.kind = EntryKind::Other;
        }
        Ok(entry)
    }

    fn canonicalize(&self, path: &Path) -> io::Result<PathBuf> {
        self.resolve(path)
    }

    fn read_dir(&self, path: &Path) -> io::Result<Vec<OsString>> {
        let folder = self.resolve(path)?;
        if self.node_at(&folder)?.entry().kind != EntryKind::Dir {
            return Err(ErrorKind::NotADirectory.into());
        }
        Ok(self.nodes.borrow().keys()
            .filter(|key| key.parent() == Some(&folder))
            .filter_map(|key| key.file_name().map(OsString::from))
            .collect())
    }

    fn create_dir(&self, path: &Path) -> io::Result<()> {
        self.insert(path, Node::Dir { mode: 0o755 })
    }

    fn create_dir_all(&self, path: &Path) -> io::Result<()> {
        let mut prefix = PathBuf::new();
        for part in path.components() {
            prefix.push(part);
            if let Err(error) = self.create_dir(&prefix) {
                if error.kind() != ErrorKind::AlreadyExists || self.metadata(&prefix)?.kind != EntryKind::Dir {
                    return Err(error);
                }
            }
        }
        Ok(())
    }

    fn remove_dir(&self, path: &Path) -> io::Result<()> {
        let folder = self.location(path)?;
        if self.node_at(&folder)?.entry().kind != EntryKind::Dir {
            return Err(ErrorKind::NotADirectory.into());
        }
        let mut nodes = self.nodes.borrow_mut();
        if has_children(&nodes, &folder) {
            return Err(ErrorKind::DirectoryNotEmpty.into());
        }
        nodes.remove(&folder);
        Ok(())
    }

    fn remove_file(&self, path: &Path) -> io::Result<()> {
        let location = self.location(path)?;
        if self.node_at(&location)?.entry().kind == EntryKind::Dir {
            return Err(ErrorKind::IsADirectory.into());
        }
        self.nodes.borrow_mut().remove(&location);
        Ok(())
    }

    fn rename(&self, from: &Path, to: &Path) -> io::Result<()> {
        let source = self.location(from)?;
        let destination = self.location(to)?;
        let mut nodes = self.nodes.borrow_mut();
        if !rename_check(&nodes, &source, &destination)? {
            return Ok(());
        }
        let moved = nodes.remove(&source).ok_or(ErrorKind::NotFound)?;
        if matches!(moved, Node::Dir { .. }) {
            let children: Vec<_> = nodes.keys().filter_map(|key| {
                let suffix = key.strip_prefix(&source).ok()?;
                Some((key.clone(), destination.join(suffix)))
            }).collect();
            for (old, new) in children {
                let child = nodes.remove(&old).ok_or(ErrorKind::NotFound)?;
                nodes.insert(new, child);
            }
        }
        nodes.insert(destination, moved);
        Ok(())
    }

    fn hard_link(&self, original: &Path, link: &Path) -> io::Result<()> {
        let node = self.node_at(&self.location(original)?)?.clone();
        self.insert(link, node)
    }

    fn symlink(&self, text: &Path, link: &Path) -> io::Result<()> {
        self.insert(link, Node::Symlink { text: text.to_owned() })
    }

    fn set_mode(&self, path: &Path, mode: u32) -> io::Result<()> {
        let location = self.resolve(path)?;
        let mode = mode & 0o7777;
        match self.nodes.borrow_mut().get_mut(&location) {
            Some(Node::File(body)) => body.mode.set(mode),
            Some(Node::Dir { mode: bits }) => *bits = mode,
            _ => return Err(ErrorKind::NotFound.into()),
        }
        Ok(())
    }

    fn write_new(&self, path: &Path, bytes: &[u8]) -> io::Result<()> {
        self.insert(path, Node::File(Rc::new(FileBody {
            bytes: RefCell::new(bytes.to_vec()),
            mode: Cell::new(0o644),
        })))
    }

    fn append(&self, path: &Path, bytes: &[u8]) -> io::Result<()> {
        self.append_bytes(path, bytes)
    }
}
