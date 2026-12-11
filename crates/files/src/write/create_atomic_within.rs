//! create_atomic_within: create a new repository file whole or not at all, inside the root and walls.

use super::create_atomic::create_atomic;
use super::prepare_target::prepare_target;
use super::target_op::TargetOp;
use super::write_with_parents;
use crate::FilesError;
use std::path::Path;

/// Creates `path` (relative to `root`, or absolute) whole or not at all, never replacing a file that exists, and
/// creates its missing parent folders inside the root and walls. Anything already at `path` answers Exists: a file, a
/// folder, or a symlink, live, dangling or pointing out of the root or walls, since the link itself is there.
///
/// `walls` is the CODETEAM_ZONE_WALLS value from the caller. Refused, with nothing written, when `path` lies outside
/// the canonical root or the walls, a symlink in its parent folders is dangling or leads out of them, or a file is
/// among its parents. A failed call removes only the folders it made. Every error names
/// `path`, except a Disk error on a `root` that cannot be canonicalised.
pub fn create_atomic_within(root: &Path, walls: Option<&str>, path: &Path, bytes: &[u8]) -> Result<(), FilesError> {
    let (_, missing) = prepare_target(root, walls, path, TargetOp::Create)?;
    write_with_parents(root, walls, path, &missing, |target| {
        create_atomic(target, bytes).map_err(|err| match err {
            FilesError::Disk { action, source, .. } => FilesError::Disk { path: path.to_path_buf(), action, source },
            FilesError::Exists { .. } => FilesError::Exists { path: path.to_path_buf() },
            other => other,
        })
    })
}
