//! FilesError's constructor for Exists.

use super::FilesError;
use std::path::PathBuf;

impl FilesError {
    /// Builds Exists for `path`: something is already at the path a create or a batch move was to fill.
    pub fn exists(path: impl Into<PathBuf>) -> Self {
        Self::Exists { path: path.into() }
    }
}
