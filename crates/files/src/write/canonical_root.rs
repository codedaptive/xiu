use crate::FilesError;
use std::fs;
use std::path::{Path, PathBuf};

pub(crate) fn canonical_root(root: &Path) -> Result<PathBuf, FilesError> {
    fs::canonicalize(root).map_err(|source| FilesError::Disk { path: root.to_path_buf(), action: "resolve", source })
}
