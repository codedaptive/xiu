use super::resolve_target::resolve_target;
use crate::disk::RealDisk;
use crate::FilesError;
use std::path::{Path, PathBuf};

pub fn resolve_path(root: &Path, walls: Option<&str>, path: &Path, follow: bool) -> Result<PathBuf, FilesError> {
    resolve_target(&RealDisk, root, walls, path, follow)
}
