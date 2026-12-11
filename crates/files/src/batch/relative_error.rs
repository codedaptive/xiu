//! relative_error: the same error with its path made relative to the repository root, with "/" separators, for the
//! batch API's answers.

use crate::error::slash_path;
use crate::FilesError;
use std::path::{Component, Path, PathBuf};

/// A path under `root` loses the root prefix and is written with "/" separators (the root itself becomes "."); a
/// relative path not under it that names a file and does not climb is written with "/" too. An absolute path not
/// under `root`, one that climbs (".."), or one that names no file (empty, or only ".") is kept as is, since a batch
/// path refused for that is answered as the caller gave it. Every other field is kept.
pub(crate) fn relative_error(root: &Path, error: FilesError) -> FilesError {
    let relative = |path: PathBuf| match path.strip_prefix(root) {
        Ok(rest) => PathBuf::from(slash_path(rest)),
        Err(_) if names_file(&path) => PathBuf::from(slash_path(&path)),
        Err(_) => path,
    };
    match error {
        FilesError::Disk { path, action, source } => FilesError::Disk { path: relative(path), action, source },
        FilesError::Exists { path, folder } => FilesError::Exists { path: relative(path), folder },
        FilesError::Missing { path } => FilesError::Missing { path: relative(path) },
        FilesError::Stale { path, expected, found } => FilesError::Stale { path: relative(path), expected, found },
        FilesError::Refused { path, reason } => FilesError::Refused { path: relative(path), reason },
    }
}

/// Only names and "." parts, with at least one name.
fn names_file(path: &Path) -> bool {
    path.components().any(|part| matches!(part, Component::Normal(_)))
        && path.components().all(|part| matches!(part, Component::Normal(_) | Component::CurDir))
}
