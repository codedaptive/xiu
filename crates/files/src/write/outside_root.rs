//! outside_root: the Refused a write answers when its path lies outside the repository root.

use crate::error::{slash_path, OUTSIDE_ROOT};
use crate::FilesError;
use std::path::Path;

/// The reason names `path` relative to `root` when it is an absolute path under it, else as the caller gave it; either
/// way with slash_path's "/" separators and "." parts dropped unless it climbs or is absolute.
pub(crate) fn outside_root(root: &Path, path: &Path) -> FilesError {
    let shown = if path.is_absolute() { path.strip_prefix(root).unwrap_or(path) } else { path };
    FilesError::refused(path, format!("{OUTSIDE_ROOT}{}", slash_path(shown)))
}
