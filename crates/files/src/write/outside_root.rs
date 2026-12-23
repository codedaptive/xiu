use crate::error::{slash_path, OUTSIDE_ROOT};
use crate::{FilesError, RefusedWhy};
use std::path::Path;

pub(crate) fn outside_root(root: &Path, canonical_root: &Path, path: &Path) -> FilesError {
    let full = root.join(path);
    let shown = if path.has_root() {
        full.strip_prefix(root).or_else(|_| full.strip_prefix(canonical_root)).unwrap_or(&full)
    } else {
        path
    };
    FilesError::refused_as(path, format!("{OUTSIDE_ROOT}{}", slash_path(shown)), RefusedWhy::OutsideRoot)
}
