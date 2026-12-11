//! write_atomic_within: write a repository file whole or not at all, through a symlink, inside the root and walls.

use super::resolve_target::resolve_target;
use super::write_atomic::write_atomic;
use crate::FilesError;
use std::path::Path;

/// Replaces or creates `path` (relative to `root`, or absolute) whole or not at all. A symlink is written through
/// to its target, so the link stays a link and the temp sits beside the target.
///
/// `walls` is the CODETEAM_ZONE_WALLS value from the caller. Refused, with nothing written, when the file or a
/// link's target lies outside the canonical root or the walls, or the link, or a symlink in its parent folders, is
/// dangling. Every error names `path`, except a Disk error on a `root` that cannot be canonicalised.
pub fn write_atomic_within(root: &Path, walls: Option<&str>, path: &Path, bytes: &[u8]) -> Result<(), FilesError> {
    let target = resolve_target(root, walls, path, true)?;
    write_atomic(&target, bytes).map_err(|err| match err {
        FilesError::Disk { action, source, .. } => FilesError::Disk { path: path.to_path_buf(), action, source },
        other => other,
    })
}
