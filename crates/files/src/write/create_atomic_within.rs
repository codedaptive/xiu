//! create_atomic_within: create a new repository file whole or not at all, inside the root and walls.

use super::create_atomic_made::create_atomic_made;
use crate::FilesError;
use std::path::Path;

/// Creates `path` (relative to `root`, or absolute) whole or not at all, never replacing a file that exists, and
/// creates its missing parent folders inside the root and walls. Anything already at `path` answers Exists: a file, a
/// folder (its folder flag set; not for a symlink to one), or a symlink, live, dangling or pointing out of the root or
/// walls, since the link itself is there.
///
/// `walls` is the CODETEAM_ZONE_WALLS value from the caller. Refused, with nothing written, when `path` lies outside
/// the canonical root or the walls, a symlink in its parent folders is dangling or leads out of them, or a file is
/// among its parents. A failed call removes only the folders it made. Every error names
/// `path`, except a Disk error on a `root` that cannot be canonicalised.
pub fn create_atomic_within(root: &Path, walls: Option<&str>, path: &Path, bytes: &[u8]) -> Result<(), FilesError> {
    create_atomic_made(root, walls, path, bytes).map(drop)
}
