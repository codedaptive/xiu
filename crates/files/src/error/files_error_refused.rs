//! FilesError's constructor for Refused.

use super::FilesError;
use std::path::Path;

impl FilesError {
    /// Builds Refused for `path`, with `reason` naming what blocked the call.
    pub(crate) fn refused(path: &Path, reason: impl Into<String>) -> Self {
        Self::Refused { path: path.to_path_buf(), reason: reason.into() }
    }
}
