//! check_parents: the parent folders a resolved target is missing, checked as the `_within` forms check them before
//! they write.

use super::check_missing_walls::check_missing_walls;
use super::missing_folders::missing_folders;
use super::target_op::TargetOp;
use super::under_a_file::UNDER_A_FILE;
use crate::FilesError;
use std::path::{Path, PathBuf};

/// The parent folders `target` (resolve_target's answer for `path`) is missing, absolute and shallowest first:
/// Refused "is under a file, not a folder" when a parent is a file or a symlink, checked first, and then for Write
/// and Create Refused when a folder they would make lies outside the walls. A parent that cannot be read for another
/// reason is a Disk error. A folder to make that is not under the canonical root is Refused "outside the repository
/// root" (naming `path`, relative to `root` or else to the
/// canonical root when absolute under either), which cannot happen: resolve_target placed the
/// target under the root. Every answer names `path`, except the Disk error on `root` when `root` cannot be
/// canonicalised. Reads only; a fenced batch runs it on every item before it writes a record, and restore_record on
/// every side before it touches one.
pub(crate) fn check_parents(
    root: &Path,
    walls: Option<&str>,
    path: &Path,
    target: &Path,
    op: TargetOp,
) -> Result<Vec<PathBuf>, FilesError> {
    let (missing, file_met) = missing_folders(path, target)?;
    if file_met {
        return Err(FilesError::refused(path, UNDER_A_FILE));
    }
    if op != TargetOp::Delete {
        check_missing_walls(root, walls, path, &missing)?;
    }
    Ok(missing)
}
