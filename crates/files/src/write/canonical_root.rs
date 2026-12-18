use crate::disk::Disk;
use crate::FilesError;
use std::path::{Path, PathBuf};

pub(crate) fn canonical_root(disk: &dyn Disk, root: &Path) -> Result<PathBuf, FilesError> {
    disk.canonicalize(root).map_err(|source| FilesError::Disk { path: root.to_path_buf(), action: "resolve", source })
}
