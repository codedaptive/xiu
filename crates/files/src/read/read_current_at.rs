use super::classify::classify;
use crate::FilesError;
use std::path::Path;

pub fn read_current_at(root: &Path, path: &Path) -> Result<Option<Vec<u8>>, FilesError> {
    classify(path, std::fs::read(root.join(path)))
}
