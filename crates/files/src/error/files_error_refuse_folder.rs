use super::{FilesError, RefusedWhy};
use std::path::Path;

impl FilesError {
    pub(crate) fn refuse_folder(path: &Path, found: Option<bool>) -> Result<(), FilesError> {
        if found == Some(true) {
            return Err(Self::refused_as(path, "is a folder", RefusedWhy::Other));
        }
        Ok(())
    }
}
