//! read_location: where a batch reads a repository path, held to the root and walls when a fence is given.

use super::resolve_target::resolve_target;
use crate::walls::Fence;
use crate::FilesError;
use std::path::{Path, PathBuf};

/// With a fence, `path` resolved by resolve_target (through a symlink when `follow` is set) and refused outside the
/// root or walls, or when the link it follows dangles; without one, `path` joined to `root` as written.
pub(crate) fn read_location(
    root: &Path,
    fence: Option<Fence<'_>>,
    path: &Path,
    follow: bool,
) -> Result<PathBuf, FilesError> {
    match fence {
        Some(Fence { walls }) => resolve_target(root, walls, path, follow),
        None => Ok(root.join(path)),
    }
}
