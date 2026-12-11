use files::FilesError;
use std::path::{Path, PathBuf};

pub fn named_as(mut error: FilesError, target: &Path, relative: &str) -> FilesError {
    if error.is_outside_root() {
        return error;
    }
    let path = match &mut error {
        FilesError::Disk { path, .. }
        | FilesError::Exists { path, .. }
        | FilesError::Missing { path }
        | FilesError::Stale { path, .. }
        | FilesError::Refused { path, .. } => path,
    };
    if path.as_path() == target {
        *path = PathBuf::from(relative);
    }
    error
}
