use crate::FilesError;
use std::path::Path;

pub(crate) fn rekey_error(path: &Path, error: FilesError) -> FilesError {
    match error {
        FilesError::Disk { action, source, .. } => FilesError::Disk { path: path.to_path_buf(), action, source },
        FilesError::Exists { folder, .. } => FilesError::Exists { path: path.to_path_buf(), folder },
        FilesError::Missing { .. } => FilesError::Missing { path: path.to_path_buf() },
        FilesError::Refused { reason, why, .. } => FilesError::refused_as(path, reason, why),
        FilesError::Stale { .. } => error,
    }
}
