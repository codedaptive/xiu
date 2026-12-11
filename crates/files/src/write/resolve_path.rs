//! resolve_path: where a `_within` form would act for a repository path, without writing anything.

use super::resolve_target::resolve_target;
use crate::FilesError;
use std::path::{Path, PathBuf};

/// Resolves `path` (relative to `root`, or absolute) against the root and the zone walls, writing, creating and
/// removing nothing.
///
/// `walls` is the CODETEAM_ZONE_WALLS value from the caller. Without `follow` a symlink at the path answers its own
/// location, as `delete_file_within` and `check_target`'s Delete see it; with `follow` it answers the link's target,
/// which must pass the same checks, and a missing target is refused as dangling. It gives these refusals: Refused
/// outside the root or walls, "has no file name", a ".." among the missing parents, and "is under a dangling symlink:
/// ..." for a dangling link among the parents; and Disk on `root` when it cannot be canonicalised (with `follow`, Disk
/// on `path` for a link that cannot be resolved for another reason). It checks nothing about what is at the resolved
/// location, so it does not refuse a parent that is a file, a folder at the path, or a missing parent above the walls;
/// `check_target` does that.
pub fn resolve_path(root: &Path, walls: Option<&str>, path: &Path, follow: bool) -> Result<PathBuf, FilesError> {
    resolve_target(root, walls, path, follow)
}
