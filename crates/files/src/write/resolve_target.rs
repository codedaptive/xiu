//! resolve_target: where a write to a repository path really lands, checked against the root and the zone walls.

use super::link_text_location::link_text_location;
use super::locate::locate;
use super::outside_root::outside_root;
use crate::error::slash_path;
use crate::{check_walls, FilesError};
use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

/// Resolves `path` (relative to `root`, or absolute in either spelling of the root) to the file a write would reach,
/// refusing it when that file lies outside the canonical root or, when `walls` are given, outside the zone walls.
///
/// locate walks the parent down from the root: a symlinked folder is followed, the first step out of the root (a link
/// leading outside, or a ".." at the root) is refused at once, a link that does not resolve is refused by where its
/// text leads, and the components that do not exist yet are appended as written. With `follow` set, a symlink at the
/// location is resolved to its target, which must pass the same checks; a link whose target is missing is judged by
/// its text, read beside the link: outside_root when it leads out of the canonical root, else "is a dangling
/// symlink". Without `follow` the link's own location is returned.
///
/// Every refusal names `path` as the caller gave it; an outside-the-root reason names `path` too, relative to `root`
/// or else to the canonical root when it is absolute under either, never the resolved location. A path a reason shows
/// is written with "/" separators unless it climbs or is absolute. A root that cannot be canonicalised is a Disk
/// error on the root; a parent link whose text cannot be read, and with `follow` a final link that cannot be resolved
/// for another reason than a missing target or whose text cannot be read, are Disk errors on `path`.
pub(crate) fn resolve_target(
    root: &Path,
    walls: Option<&str>,
    path: &Path,
    follow: bool,
) -> Result<PathBuf, FilesError> {
    let canonical_root = fs::canonicalize(root)
        .map_err(|source| FilesError::Disk { path: root.to_path_buf(), action: "resolve", source })?;
    let location = locate(root, &canonical_root, path)?;
    check_inside(&canonical_root, root, walls, path, &location)?;
    let is_link = fs::symlink_metadata(&location).is_ok_and(|metadata| metadata.file_type().is_symlink());
    if !follow || !is_link {
        return Ok(location);
    }
    let target = match fs::canonicalize(&location) {
        Ok(target) => target,
        Err(source) if matches!(source.kind(), ErrorKind::NotFound | ErrorKind::NotADirectory) => {
            return Err(dangling(root, &canonical_root, path, &location));
        }
        Err(source) => return Err(FilesError::Disk { path: path.to_path_buf(), action: "resolve", source }),
    };
    check_inside(&canonical_root, root, walls, path, &target)?;
    Ok(target)
}

/// The refusal for the link at `location` whose target is missing: outside_root when its text leads out of the
/// canonical root, else "is a dangling symlink"; a Disk error on `path` when the text cannot be read.
fn dangling(root: &Path, canonical_root: &Path, path: &Path, location: &Path) -> FilesError {
    let text = match fs::read_link(location) {
        Ok(text) => text,
        Err(source) => return FilesError::Disk { path: path.to_path_buf(), action: "resolve", source },
    };
    // The text is read beside the link; joining keeps absolute text as it is.
    if !link_text_location(&location.parent().unwrap_or(location).join(text)).starts_with(canonical_root) {
        return outside_root(root, canonical_root, path);
    }
    FilesError::refused(path, "is a dangling symlink")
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
        return Err(outside_root(root, canonical_root, path));
    };
    match (relative.to_str(), walls) {
        (Some(_), _) => check_walls(walls, &[slash_path(relative)]).map_err(|err| match err {
            FilesError::Refused { reason, .. } => FilesError::refused(path, reason),
            other => other,
        }),
        // The walls matcher reads UTF-8 only, so a name it cannot read is refused rather than let through.
        (None, Some(_)) => Err(FilesError::refused(path, format!("outside the zone walls: {}", slash_path(relative)))),
        (None, None) => Ok(()),
    }
}
