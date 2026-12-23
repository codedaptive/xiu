use super::MemoryDisk;
use std::io;
use std::path::Path;

impl MemoryDisk {
    pub fn fail_read(&self, path: &Path, kind: io::ErrorKind) {
        self.read_faults.borrow_mut().insert(path.to_path_buf(), kind);
    }
}
