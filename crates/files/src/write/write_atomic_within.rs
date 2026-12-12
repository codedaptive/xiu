//! write_atomic_within: write a repository file whole or not at all, through a symlink, inside the root and walls.

use super::write_atomic_made::write_atomic_made;
use crate::FilesError;
use std::path::Path;

/// Replaces or creates `path` (relative to `root`, or absolute) whole or not at all, creating its missing parent
/// folders inside the root and walls. A symlink is written through to its target, so the link stays a link and the
/// temp sits beside the target.
///
/// `walls` is the CODETEAM_ZONE_WALLS value from the caller. Refused, with nothing written, when the file or a
/// link's target lies outside the canonical root or the walls, the link, or a symlink in its parent folders, is
/// dangling, a folder is at the path, or a file is among its parents. A failed call removes only the folders it made.
/// Every error names `path`, except a Disk error on a `root` that cannot be canonicalised.
pub fn write_atomic_within(root: &Path, walls: Option<&str>, path: &Path, bytes: &[u8]) -> Result<(), FilesError> {
    write_atomic_made(root, walls, path, bytes).map(drop)
}
