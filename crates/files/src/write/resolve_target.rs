//! resolve_target: where a write to a repository path really lands, checked against the root and the zone walls.

use crate::error::slash_path;
use crate::{check_walls, FilesError};
use std::fs;
use std::io::ErrorKind;
use std::path::{Component, Path, PathBuf};

/// Resolves `path` (relative to `root`, or absolute) to the file a write would reach, refusing it when that file
/// lies outside the canonical root or, when `walls` are given, outside the zone walls.
///
/// The parent chain is canonicalised, so a symlinked folder partway down is followed; the components that do not
/// exist yet are appended as written, and a ".." or a dangling symlink among them is refused. With `follow` set, a
/// symlink at the location is resolved to its target, which must pass the same checks; a link whose target is
/// missing is refused as dangling. Without `follow` the link's own location is returned.
///
/// Every refusal names `path` as the caller gave it; an outside-the-root reason names `path` too, relative to
/// `root` when it is absolute under it, never the resolved location. A path a reason shows is written with "/"
/// separators unless it climbs or is absolute. A root that cannot be canonicalised is a Disk error on the root; a
/// link that cannot be resolved for another reason is a Disk error on `path`.
pub(crate) fn resolve_target(
    root: &Path,
    walls: Option<&str>,
    path: &Path,
    follow: bool,
) -> Result<PathBuf, FilesError> {
    let canonical_root = fs::canonicalize(root)
        .map_err(|source| FilesError::Disk { path: root.to_path_buf(), action: "resolve", source })?;
    let location = locate(root, path)?;
    check_inside(&canonical_root, root, walls, path, &location)?;
    let is_link = fs::symlink_metadata(&location).is_ok_and(|metadata| metadata.file_type().is_symlink());
    if !follow || !is_link {
        return Ok(location);
    }
    let target = fs::canonicalize(&location).map_err(|source| match source.kind() {
        ErrorKind::NotFound | ErrorKind::NotADirectory => refused(path, "is a dangling symlink".to_string()),
        _ => FilesError::Disk { path: path.to_path_buf(), action: "resolve", source },
    })?;
    check_inside(&canonical_root, root, walls, path, &target)?;
    Ok(target)
}

/// The link's own location: the longest existing ancestor of the parent canonicalised, then the rest of the
/// parent and the file name appended as written. A symlink among the skipped ancestors is dangling and refused.
fn locate(root: &Path, path: &Path) -> Result<PathBuf, FilesError> {
    let full = root.join(path);
    let (Some(parent), Some(name)) = (full.parent(), full.file_name()) else {
        return Err(refused(path, "has no file name".to_string()));
    };
    // The root exists (it was canonicalised first) and is an ancestor of any path under it, and an absolute path's
    // ancestors end at the filesystem root; if none canonicalises, the path is refused as outside the root.
    let mut found = None;
    for ancestor in parent.ancestors() {
        if let Ok(canonical) = fs::canonicalize(ancestor) {
            found = Some((canonical, ancestor));
            break;
        }
        if fs::symlink_metadata(ancestor).is_ok_and(|metadata| metadata.file_type().is_symlink()) {
            let shown = ancestor.strip_prefix(root).unwrap_or(ancestor);
            return Err(refused(path, format!("is under a dangling symlink: {}", slash_path(shown))));
        }
    }
    let Some((mut location, ancestor)) = found else {
        return Err(outside_root(root, path));
    };
    let rest = parent.strip_prefix(ancestor).unwrap_or(Path::new(""));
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
    root: &Path,
    walls: Option<&str>,
    path: &Path,
    location: &Path,
) -> Result<(), FilesError> {
    let Ok(relative) = location.strip_prefix(canonical_root) else {
        return Err(outside_root(root, path));
    };
    match (relative.to_str(), walls) {
        (Some(_), _) => check_walls(walls, &[slash_path(relative)]).map_err(|err| match err {
            FilesError::Refused { reason, .. } => refused(path, reason),
            other => other,
        }),
        // The walls matcher reads UTF-8 only, so a name it cannot read is refused rather than let through.
        (None, Some(_)) => Err(refused(path, format!("outside the zone walls: {}", slash_path(relative)))),
        (None, None) => Ok(()),
    }
}

/// The reason names `path` relative to `root` when it is an absolute path under it, else as the caller gave it; either
/// way with "/" separators unless it climbs or is absolute.
fn outside_root(root: &Path, path: &Path) -> FilesError {
    let shown = if path.is_absolute() { path.strip_prefix(root).unwrap_or(path) } else { path };
    refused(path, format!("outside the repository root: {}", slash_path(shown)))
}

fn refused(path: &Path, reason: String) -> FilesError {
    FilesError::Refused { path: path.to_path_buf(), reason }
}
