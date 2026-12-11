use super::resolve_target::resolve_target;
use crate::walls::Fence;
use crate::FilesError;
use std::path::{Path, PathBuf};

pub(crate) fn read_location(
    root: &Path,
    fence: Fence<'_>,
    path: &Path,
    follow: bool,
) -> Result<PathBuf, FilesError> {
    resolve_target(root, fence.walls, path, follow)
}
