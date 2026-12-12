//! FilesError's constructor for Exists when what is there is a folder.

use super::FilesError;
use std::path::PathBuf;

impl FilesError {
    /// Builds Exists for `path` with `folder` true: a folder is already at the path a create or a batch move was
    /// to fill.
    pub fn exists_folder(path: impl Into<PathBuf>) -> Self {
        Self::Exists { path: path.into(), folder: true }
    }
}
