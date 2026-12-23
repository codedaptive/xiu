use super::MemoryDisk;
use std::path::Path;

impl MemoryDisk {
    pub fn other_at_read(&self, path: &Path) {
        self.other_at_read.borrow_mut().insert(path.to_path_buf());
    }
}
