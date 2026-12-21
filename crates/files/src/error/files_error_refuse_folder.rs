use super::FilesError;
use std::path::Path;

impl FilesError {
    pub(crate) fn refuse_folder(path: &Path, found: Option<bool>) -> Result<(), FilesError> {
        if found == Some(true) {
            return Err(Self::refused(path, "is a folder"));
        }
        Ok(())
    }
}
