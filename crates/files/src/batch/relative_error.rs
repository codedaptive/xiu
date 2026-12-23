use crate::error::slash_path;
use crate::FilesError;
use std::path::{Component, Path, PathBuf};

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
        FilesError::Refused { path, reason, why } => FilesError::Refused { path: relative(path), reason, why },
    }
}

fn names_file(path: &Path) -> bool {
    path.components().any(|part| matches!(part, Component::Normal(_)))
        && path.components().all(|part| matches!(part, Component::Normal(_) | Component::CurDir))
}
