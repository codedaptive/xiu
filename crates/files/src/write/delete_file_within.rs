//! delete_file_within: remove a repository file, or a symlink itself, inside the root and walls.

use super::delete_file::delete_file;
use super::prepare_target::prepare_target;
use super::target_op::TargetOp;
use crate::FilesError;
use std::path::Path;

/// Removes `path` (relative to `root`, or absolute). A symlink is removed itself, never its target, so only the
/// link's own location is checked.
///
/// `walls` is the CODETEAM_ZONE_WALLS value from the caller. Refused, with nothing removed, when the location lies
/// outside the canonical root or the walls, under a dangling symlink or a file in its parent folders, or a folder is
/// at the path; Missing when nothing is there. Every error names `path`, except a Disk error on a `root` that cannot
/// be canonicalised.
pub fn delete_file_within(root: &Path, walls: Option<&str>, path: &Path) -> Result<(), FilesError> {
    let (location, _) = prepare_target(root, walls, path, TargetOp::Delete)?;
    delete_file(&location).map_err(|err| match err {
        FilesError::Disk { action, source, .. } => FilesError::Disk { path: path.to_path_buf(), action, source },
        FilesError::Missing { .. } => FilesError::Missing { path: path.to_path_buf() },
        other => other,
    })
}
