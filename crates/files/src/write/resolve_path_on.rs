use super::resolve_target::resolve_target;
use crate::disk::Disk;
use crate::FilesError;
use std::path::{Path, PathBuf};

pub fn resolve_path_on(
    disk: &dyn Disk,
    root: &Path,
    walls: Option<&str>,
    path: &Path,
    follow: bool,
) -> Result<PathBuf, FilesError> {
    resolve_target(disk, root, walls, path, follow)
}
