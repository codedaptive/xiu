//! outside_root: the Refused a write answers when its path lies outside the repository root.

use crate::error::{slash_path, OUTSIDE_ROOT};
use crate::FilesError;
use std::path::Path;

/// The reason names an absolute `path` relative to `root` when it is under it, else relative to `canonical_root` when
/// under that, else as the caller gave it, like a relative `path`; either way with slash_path's "/" separators and "."
/// parts dropped unless it climbs or is absolute.
pub(crate) fn outside_root(root: &Path, canonical_root: &Path, path: &Path) -> FilesError {
    let shown = if path.is_absolute() {
        path.strip_prefix(root).or_else(|_| path.strip_prefix(canonical_root)).unwrap_or(path)
    } else {
        path
    };
    FilesError::refused(path, format!("{OUTSIDE_ROOT}{}", slash_path(shown)))
}
