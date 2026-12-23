use super::{FilesError, RefusedWhy};
use std::path::Path;

impl FilesError {
    pub fn refused_as(path: &Path, reason: impl Into<String>, why: RefusedWhy) -> Self {
        Self::Refused { path: path.to_path_buf(), reason: reason.into(), why }
    }
}
