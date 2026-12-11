//! prepare_target: the file a `_within` form would reach and the parent folders it would have to make, answered as
//! that form answers before it writes.

use super::check_parents::check_parents;
use super::resolve_target::resolve_target;
use super::target_op::TargetOp;
use crate::FilesError;
use std::fs;
use std::io::{self, ErrorKind};
use std::path::{Path, PathBuf};

/// The reason every check gives when a parent of the path is a file or a symlink rather than a folder.
pub(crate) const UNDER_A_FILE: &str = "is under a file, not a folder";

/// Resolves `path` (relative to `root`, or absolute) with resolve_target, following a final symlink for Write only,
/// and answers the resolved target with its missing parent folders, absolute and shallowest first. Reads only.
///
/// After resolve_target's own answers: Refused "is under a file, not a folder" when a parent is a file or a symlink;
/// for Write and Create, Refused when a folder they would make lies outside the walls; for Write and Delete, Refused
/// "is a folder" when a folder is at the target; for Create, Exists when anything is there, a folder or any symlink
/// included; for Delete, Missing when nothing is there, missing parents included. A parent or target that cannot
/// be read for another reason is a Disk error. Every answer names `path` as the caller gave it, except the Disk
/// error on a `root` that cannot be canonicalised, which names `root`.
pub(crate) fn prepare_target(
    root: &Path,
    walls: Option<&str>,
    path: &Path,
    op: TargetOp,
) -> Result<(PathBuf, Vec<PathBuf>), FilesError> {
    // Only Write goes through a final link; Create looks at what is at the path itself, so any link there is Exists.
    let target = resolve_target(root, walls, path, op == TargetOp::Write)?;
    let missing = check_parents(root, walls, path, &target, op)?;
    match (op, fs::symlink_metadata(&target)) {
        (TargetOp::Create, Ok(_)) => Err(FilesError::exists(path)),
        (_, Ok(metadata)) if metadata.is_dir() => Err(refused(path, "is a folder")),
        (TargetOp::Delete, Err(source)) if source.kind() == ErrorKind::NotFound => {
            Err(FilesError::Missing { path: path.to_path_buf() })
        }
        (_, Ok(_)) => Ok((target, missing)),
        (_, Err(source)) if source.kind() == ErrorKind::NotFound => Ok((target, missing)),
        (_, Err(source)) => Err(disk(path, source)),
    }
}

fn refused(path: &Path, reason: &str) -> FilesError {
    FilesError::Refused { path: path.to_path_buf(), reason: reason.to_string() }
}

fn disk(path: &Path, source: io::Error) -> FilesError {
    FilesError::Disk { path: path.to_path_buf(), action: "resolve", source }
}
