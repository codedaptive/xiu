use super::classify::classify;
use crate::disk::{Disk, RealDisk};
use crate::FilesError;
use std::path::Path;

pub fn read_current_at(root: &Path, path: &Path) -> Result<Option<Vec<u8>>, FilesError> {
    crate::record::check_batch_path(path)?;
    classify(path, RealDisk.read(&root.join(path)))
}
