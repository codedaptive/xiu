use super::canonical_root::canonical_root;
use super::is_link::is_link;
use super::link_text_location::link_text_location;
use super::locate::locate;
use super::outside_root::outside_root;
use super::rekey_error::rekey_error;
use crate::error::slash_path;
use crate::{check_walls, FilesError};
use std::fs;
use std::path::{Path, PathBuf};

pub(crate) fn resolve_target(
    root: &Path,
    walls: Option<&str>,
    path: &Path,
    follow: bool,
) -> Result<PathBuf, FilesError> {
    let canonical_root = canonical_root(root)?;
    let location = locate(root, &canonical_root, path)?;
    check_inside(&canonical_root, root, walls, path, &location)?;
    let is_link = is_link(&location);
    if !follow || !is_link {
        return Ok(location);
    }
    let Ok(target) = fs::canonicalize(&location) else {
        link_text_location(root, &canonical_root, path, &location)?;
        return Err(FilesError::refused(path, "is a dangling symlink"));
    };
    check_inside(&canonical_root, root, walls, path, &target)?;
    Ok(target)
}

fn check_inside(
    canonical_root: &Path,
    root: &Path,
    walls: Option<&str>,
    path: &Path,
    location: &Path,
) -> Result<(), FilesError> {
    let Ok(relative) = location.strip_prefix(canonical_root) else {
        return Err(outside_root(root, canonical_root, path));
    };
    match (relative.to_str(), walls) {
        (Some(_), _) => check_walls(walls, &[slash_path(relative)]).map_err(|err| rekey_error(path, err)),
        (None, Some(_)) => Err(FilesError::refused(path, format!("outside the zone walls: {}", slash_path(relative)))),
        (None, None) => Ok(()),
    }
}
