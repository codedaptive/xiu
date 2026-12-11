//! create_atomic_within: create a new repository file whole or not at all, inside the root and walls.

use super::create_atomic::create_atomic;
use super::resolve_target::resolve_target;
use crate::FilesError;
use std::path::Path;

/// Creates `path` (relative to `root`, or absolute) whole or not at all, never replacing a file that exists.
/// A live symlink's target exists, so a link at `path` answers Exists.
///
/// `walls` is the CODETEAM_ZONE_WALLS value from the caller. Refused, with nothing written, when the file or a
/// link's target lies outside the canonical root or the walls, or the link, or a symlink in its parent folders, is
/// dangling. Every error names `path`, except a Disk error on a `root` that cannot be canonicalised.
pub fn create_atomic_within(root: &Path, walls: Option<&str>, path: &Path, bytes: &[u8]) -> Result<(), FilesError> {
    let target = resolve_target(root, walls, path, true)?;
    create_atomic(&target, bytes).map_err(|err| match err {
        FilesError::Disk { action, source, .. } => FilesError::Disk { path: path.to_path_buf(), action, source },
        FilesError::Exists { .. } => FilesError::Exists { path: path.to_path_buf() },
        other => other,
    })
}
