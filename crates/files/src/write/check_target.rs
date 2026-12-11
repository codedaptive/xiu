//! check_target: whether a `_within` write form would refuse a repository path, without writing anything.

use super::resolve_target::resolve_target;
use super::target_op::TargetOp;
use crate::FilesError;
use std::path::Path;

/// Answers whether `path` (relative to `root`, or absolute) passes the root and walls checks of the form `op`
/// names, writing and removing nothing.
///
/// `walls` is the CODETEAM_ZONE_WALLS value from the caller. Write and Create follow a final symlink and refuse a
/// dangling one, as `write_atomic_within` and `create_atomic_within` do; Delete checks the link's own location, as
/// `delete_file_within` does. Refused when the location, or a followed link's target, lies outside the canonical
/// root or the walls, or under a dangling symlink in its parent folders. Disk on `root` when it cannot be
/// canonicalised, and on `path` when a followed link cannot be resolved for another reason. It never answers Exists or
/// Missing: it does not look at whether the file exists.
pub fn check_target(root: &Path, walls: Option<&str>, path: &Path, op: TargetOp) -> Result<(), FilesError> {
    resolve_target(root, walls, path, op != TargetOp::Delete).map(drop)
}
