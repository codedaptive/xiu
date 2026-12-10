//! relative_error: the same error with its path made relative to the repository root, for the batch API's answers.

use crate::FilesError;
use std::path::{Path, PathBuf};

/// A path under `root` loses the root prefix (the root itself becomes "."); a path not under it is kept as is. Every
/// other field is kept.
pub(crate) fn relative_error(root: &Path, error: FilesError) -> FilesError {
    let relative = |path: PathBuf| match path.strip_prefix(root) {
        Ok(rest) if rest.as_os_str().is_empty() => PathBuf::from("."),
        Ok(rest) => rest.to_path_buf(),
        Err(_) => path,
    };
    match error {
        FilesError::Disk { path, action, source } => FilesError::Disk { path: relative(path), action, source },
        FilesError::Exists { path } => FilesError::Exists { path: relative(path) },
        FilesError::Missing { path } => FilesError::Missing { path: relative(path) },
        FilesError::Stale { path, expected, found } => FilesError::Stale { path: relative(path), expected, found },
        FilesError::Refused { path, reason } => FilesError::Refused { path: relative(path), reason },
    }
}
