//! check_missing_walls: the walls check on the folders a write would make.

use super::outside_root::outside_root;
use crate::error::slash_path;
use crate::{check_walls, FilesError};
use std::fs;
use std::path::{Path, PathBuf};

/// Refuses, naming `path`, when the shallowest of `missing` (the folders a write to `path` would make, shallowest
/// first, as missing_folders gives them) lies outside the walls (a folder above a wall is outside it); every deeper
/// one is under it, so one check covers them all. No folder missing is Ok. A folder not under the canonical root is
/// Refused "outside the repository root" (naming `path`, relative to `root` or else to the canonical root when
/// absolute under either), which cannot happen: both callers, check_parents and check_new_folders, take `missing`
/// from a target resolve_target placed under the root. The Disk error on `root` is only for a `root` that cannot be
/// canonicalised.
pub(crate) fn check_missing_walls(
    root: &Path,
    walls: Option<&str>,
    path: &Path,
    missing: &[PathBuf],
) -> Result<(), FilesError> {
    let Some(first) = missing.first() else {
        return Ok(());
    };
    let canonical_root = fs::canonicalize(root)
        .map_err(|source| FilesError::Disk { path: root.to_path_buf(), action: "resolve", source })?;
    let relative = first.strip_prefix(&canonical_root).map_err(|_| outside_root(root, &canonical_root, path))?;
    if let Err(FilesError::Refused { reason, .. }) = check_walls(walls, &[slash_path(relative)]) {
        return Err(FilesError::refused(path, reason));
    }
    Ok(())
}
