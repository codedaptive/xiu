//! resolve_path: where a `_within` form would act for a repository path, without writing anything.

use super::resolve_target::resolve_target;
use crate::FilesError;
use std::path::{Path, PathBuf};

/// Resolves `path` (relative to `root`, or absolute) against the root and the zone walls, writing, creating and
/// removing nothing.
///
/// `walls` is the CODETEAM_ZONE_WALLS value from the caller. Without `follow` a symlink at the path answers its own
/// location, as `delete_file_within` and `check_target`'s Delete see it; with `follow` it answers the link's target,
/// which must pass the same checks, and a missing target is refused as dangling. The answers are the ones the
/// `_within` forms and `check_target` reach: Refused outside the root or walls, or "is under a dangling symlink: ..."
/// for a dangling link among the parents, and Disk on `root` when it cannot be canonicalised.
pub fn resolve_path(root: &Path, walls: Option<&str>, path: &Path, follow: bool) -> Result<PathBuf, FilesError> {
    resolve_target(root, walls, path, follow)
}
