use super::classify::classify;
use crate::FilesError;
use std::path::Path;

pub(crate) fn read_current(path: &Path) -> Result<Option<Vec<u8>>, FilesError> {
    classify(path, std::fs::read(path))
}
