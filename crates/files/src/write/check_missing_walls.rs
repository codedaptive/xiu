use super::canonical_root::canonical_root;
use super::outside_root::outside_root;
use super::rekey_error::rekey_error;
use crate::disk::Disk;
use crate::error::slash_path;
use crate::{check_walls, FilesError};
use std::path::{Path, PathBuf};

pub(crate) fn check_missing_walls(
    disk: &dyn Disk,
    root: &Path,
    walls: Option<&str>,
    path: &Path,
    missing: &[PathBuf],
) -> Result<(), FilesError> {
    let Some(first) = missing.first() else {
        return Ok(());
    };
    let canonical_root = canonical_root(disk, root)?;
    let relative = first.strip_prefix(&canonical_root).map_err(|_| outside_root(root, &canonical_root, path))?;
    check_walls(walls, &[slash_path(relative)]).map_err(|err| rekey_error(path, err))?;
    Ok(())
}
