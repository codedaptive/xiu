//! resolve_target: where a write to a repository path really lands, checked against the root and the zone walls.

use crate::{check_walls, FilesError};
use std::fs;
use std::io::ErrorKind;
use std::path::{Component, Path, PathBuf};

/// Resolves `path` (relative to `root`, or absolute) to the file a write would reach, refusing it when that file
/// lies outside the canonical root or, when `walls` are given, outside the zone walls.
///
/// The parent chain is canonicalised, so a symlinked folder partway down is followed; the components that do not
/// exist yet are appended as written, and a ".." among them is refused. With `follow` set, a symlink at the
/// location is resolved to its target, which must pass the same checks; a link whose target is missing is
/// refused as dangling. Without `follow` the link's own location is returned.
///
/// Every refusal names `path` as the caller gave it. A root that cannot be canonicalised is a Disk error on the
/// root; a link that cannot be resolved for another reason is a Disk error on `path`.
pub(crate) fn resolve_target(
    root: &Path,
    walls: Option<&str>,
    path: &Path,
    follow: bool,
) -> Result<PathBuf, FilesError> {
    let canonical_root = fs::canonicalize(root)
        .map_err(|source| FilesError::Disk { path: root.to_path_buf(), action: "resolve", source })?;
    let location = locate(&root.join(path), path)?;
    check_inside(&canonical_root, walls, path, &location)?;
    let is_link = fs::symlink_metadata(&location).is_ok_and(|metadata| metadata.file_type().is_symlink());
    if !follow || !is_link {
        return Ok(location);
    }
    let target = fs::canonicalize(&location).map_err(|source| match source.kind() {
        ErrorKind::NotFound | ErrorKind::NotADirectory => refused(path, "is a dangling symlink".to_string()),
        _ => FilesError::Disk { path: path.to_path_buf(), action: "resolve", source },
    })?;
    check_inside(&canonical_root, walls, path, &target)?;
    Ok(target)
}

/// The link's own location: the longest existing ancestor of `full`'s parent canonicalised, then the rest of the
/// parent and the file name appended as written.
fn locate(full: &Path, path: &Path) -> Result<PathBuf, FilesError> {
    let (Some(parent), Some(name)) = (full.parent(), full.file_name()) else {
        return Err(refused(path, "has no file name".to_string()));
    };
    // Ancestors end at the filesystem root, which exists, so one is found; check_inside holds the result to the root.
    let Some((mut location, rest)) = parent
        .ancestors()
        .find_map(|ancestor| Some((fs::canonicalize(ancestor).ok()?, parent.strip_prefix(ancestor).ok()?)))
    else {
        return Err(outside_root(path, full));
    };
    for component in rest.components() {
        match component {
            Component::Normal(part) => location.push(part),
            Component::CurDir => {}
            _ => return Err(refused(path, "climbs out of its folder with \"..\"".to_string())),
        }
    }
    location.push(name);
    Ok(location)
}

/// Refuses `location` when it is outside the canonical root, then when its root-relative path is outside the walls.
fn check_inside(
    canonical_root: &Path,
    walls: Option<&str>,
    path: &Path,
    location: &Path,
) -> Result<(), FilesError> {
    let Ok(relative) = location.strip_prefix(canonical_root) else {
        return Err(outside_root(path, location));
    };
    match (relative.to_str(), walls) {
        (Some(relative), _) => check_walls(walls, &[relative]).map_err(|err| match err {
            FilesError::Refused { reason, .. } => refused(path, reason),
            other => other,
        }),
        // The walls matcher reads UTF-8 only, so a name it cannot read is refused rather than let through.
        (None, Some(_)) => Err(refused(path, format!("outside the zone walls: {}", relative.display()))),
        (None, None) => Ok(()),
    }
}

fn outside_root(path: &Path, location: &Path) -> FilesError {
    refused(path, format!("outside the repository root: {}", location.display()))
}

fn refused(path: &Path, reason: String) -> FilesError {
    FilesError::Refused { path: path.to_path_buf(), reason }
}
