//! resolve_path: where a `_within` form would act for a repository path, without writing anything.

use super::resolve_target::resolve_target;
use crate::FilesError;
use std::path::{Path, PathBuf};

/// Resolves `path` (relative to `root`, or absolute) against the root and the zone walls, writing, creating and
/// removing nothing.
///
/// `walls` is the CODETEAM_ZONE_WALLS value from the caller. Without `follow` a symlink at the path answers its own
/// location, as `delete_file_within` and `check_target`'s Delete see it; with `follow` it answers the link's target,
/// which must pass the same checks, and a target that does not resolve (missing, looping or denied) is refused as "is a
/// dangling symlink" (outside the root when its text leads out of it). It gives these refusals: Refused outside the
/// root (a parent link leading out of it, or a ".." at the root, answers so first) or the walls, "has no file name", a
/// ".." after a file or a missing parent, and "is under a dangling symlink: ..." for a parent link that does not
/// resolve whose text stays inside the root (text leading outside answers outside the root); and Disk on `root` when
/// it cannot be canonicalised (Disk on `path` for a link that does not resolve and whose text cannot be read). It checks nothing about what is at the
/// resolved location, so it does not refuse a parent that is a file, a folder at the path, or a missing parent above
/// the walls; `check_target` does that.
pub fn resolve_path(root: &Path, walls: Option<&str>, path: &Path, follow: bool) -> Result<PathBuf, FilesError> {
    resolve_target(root, walls, path, follow)
}
