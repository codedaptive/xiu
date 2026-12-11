//! check_parents: the parent folders a resolved target is missing, checked as the `_within` forms check them before
//! they write.

use super::outside_root::outside_root;
use super::target_op::TargetOp;
use super::under_a_file::UNDER_A_FILE;
use crate::error::slash_path;
use crate::{check_walls, FilesError};
use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

/// The parent folders `target` (resolve_target's answer for `path`) is missing, absolute and shallowest first:
/// Refused "is under a file, not a folder" when a parent is a file, and for Write and Create Refused
/// when a folder they would make lies outside the walls. A parent that cannot be read for another reason is a Disk
/// error. A folder to make that is not under the canonical root is Refused "outside the repository root" (naming
/// `path`, relative to `root` when absolute under it), which cannot happen: resolve_target placed the target under
/// the root. Every answer names `path`, except the Disk error on `root` when `root` cannot be canonicalised. Reads
/// only; a fenced batch runs it on every item before it writes a record, and restore_record on every side before it
/// touches one.
pub(crate) fn check_parents(
    root: &Path,
    walls: Option<&str>,
    path: &Path,
    target: &Path,
    op: TargetOp,
) -> Result<Vec<PathBuf>, FilesError> {
    let missing = missing_parents(path, target)?;
    if op != TargetOp::Delete {
        check_missing_walls(root, walls, path, &missing)?;
    }
    Ok(missing)
}

/// Walks up from the target's parent without following links until it meets a folder. The resolved target's
/// existing ancestors are canonical, so a symlink met here is not a folder the form could write under.
fn missing_parents(path: &Path, target: &Path) -> Result<Vec<PathBuf>, FilesError> {
    let mut missing = Vec::new();
    for ancestor in target.ancestors().skip(1) {
        match fs::symlink_metadata(ancestor) {
            Ok(metadata) if metadata.is_dir() => break,
            Ok(_) => return Err(FilesError::refused(path, UNDER_A_FILE)),
            Err(source) if matches!(source.kind(), ErrorKind::NotFound | ErrorKind::NotADirectory) => {
                missing.push(ancestor.to_path_buf());
            }
            Err(source) => return Err(FilesError::Disk { path: path.to_path_buf(), action: "resolve", source }),
        }
    }
    missing.reverse();
    Ok(missing)
}

/// Refuses when the shallowest folder Write or Create would make lies outside the walls (a folder above a wall is
/// outside it); every deeper one is under it, so one check covers them all. A folder not under the canonical root is
/// Refused "outside the repository root" (naming `path`, relative to `root` when absolute under it), which cannot
/// happen: resolve_target placed the target under the root. The Disk error on `root` is only for a `root` that cannot
/// be canonicalised.
fn check_missing_walls(root: &Path, walls: Option<&str>, path: &Path, missing: &[PathBuf]) -> Result<(), FilesError> {
    let Some(first) = missing.first() else {
        return Ok(());
    };
    let canonical_root = fs::canonicalize(root)
        .map_err(|source| FilesError::Disk { path: root.to_path_buf(), action: "resolve", source })?;
    let relative = first.strip_prefix(&canonical_root).map_err(|_| outside_root(root, path))?;
    if let Err(FilesError::Refused { reason, .. }) = check_walls(walls, &[slash_path(relative)]) {
        return Err(FilesError::refused(path, reason));
    }
    Ok(())
}
