use std::path::Path;

use super::scratch_dir::ScratchDir;

impl ScratchDir {
    pub fn path(&self) -> &Path {
        &self.0
    }
}
