//! check_target: what a `_within` write form would answer for a repository path, without writing anything.

use super::prepare_target::prepare_target;
use super::target_op::TargetOp;
use crate::FilesError;
use std::path::Path;

/// Answers for `path` (relative to `root`, or absolute) exactly as the form `op` names answers before it writes,
/// writing, creating and removing nothing.
///
/// `walls` is the CODETEAM_ZONE_WALLS value from the caller. Write follows a final symlink and refuses a dangling
/// one, as `write_atomic_within` does; Create answers Exists for any symlink at the path, as `create_atomic_within`
/// does; Delete checks the link's own location, as `delete_file_within` does. The answers are the form's: Refused
/// (outside the root or walls, under a dangling symlink or a file, or a folder at the path for Write and Delete),
/// Exists for Create, Missing for Delete, and Disk on `root` when it cannot be canonicalised or on `path` when a link
/// or its metadata cannot be read. For Write and Create a missing parent folder inside the walls answers Ok, since
/// they make it; one above the walls is Refused. The one answer it cannot predict is a disk failure during the write
/// itself.
pub fn check_target(root: &Path, walls: Option<&str>, path: &Path, op: TargetOp) -> Result<(), FilesError> {
    prepare_target(root, walls, path, op).map(drop)
}
