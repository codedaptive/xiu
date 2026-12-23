use super::{FilesError, RefusedWhy};
use std::path::Path;

impl FilesError {
    pub fn refused(path: &Path, reason: impl Into<String>) -> Self {
        Self::refused_as(path, reason, RefusedWhy::Other)
    }
}
