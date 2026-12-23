use super::memory_disk_node::MemoryDiskNode as Node;
use super::{Disk, MemoryDisk};
use std::io::{self, ErrorKind};
use std::path::Path;

impl MemoryDisk {
    pub(super) fn append_bytes(&self, path: &Path, bytes: &[u8]) -> io::Result<()> {
        let location = self.location(path)?;
        let node = match self.node_at(&location) {
            Ok(node) => node,
            Err(error) if error.kind() == ErrorKind::NotFound => return self.write_new(path, bytes),
            Err(error) => return Err(error),
        };
        match &*node {
            Node::File(body) => {
                body.bytes.borrow_mut().extend_from_slice(bytes);
                Ok(())
            }
            Node::Symlink { .. } | Node::Other => Err(ErrorKind::InvalidInput.into()),
            Node::Dir { .. } => Err(ErrorKind::IsADirectory.into()),
        }
    }
}
