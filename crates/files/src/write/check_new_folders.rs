//! check_new_folders: whether the folders a write to a path would make lie inside the zone walls.

use super::check_missing_walls::check_missing_walls;
use super::missing_folders::missing_folders;
use super::resolve_target::resolve_target;
use crate::FilesError;
use std::path::Path;

/// Answers whether a write to `path` (relative to `root`, or absolute) may make the parent folders it is missing:
/// Refused, naming `path`, when the shallowest folder it would make lies outside `walls`. Ok when no folder is
/// missing, when every one would lie inside the walls, or when a parent is a file or a symlink (the write itself
/// refuses that). The path is resolved as a move destination is: a link at the path is checked at its own location
/// and not followed, so a path outside the root or the walls, one that climbs with ".." after a missing folder, or
/// one under a dangling symlink is refused as resolve_target refuses it. A write follows a final link; this check
/// does not. A root that cannot be canonicalised is a Disk error on the root; a parent that cannot be read for
/// another reason is a Disk error naming `path`. Writes nothing.
pub fn check_new_folders(root: &Path, walls: Option<&str>, path: &Path) -> Result<(), FilesError> {
    let target = resolve_target(root, walls, path, false)?;
    let (missing, file_met) = missing_folders(path, &target)?;
    if file_met {
        return Ok(());
    }
    check_missing_walls(root, walls, path, &missing)
}
