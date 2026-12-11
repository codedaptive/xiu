//! locate: the location a repository path names, found by walking its parent folders down from the root.

use super::outside_root::outside_root;
use crate::error::slash_path;
use crate::FilesError;
use std::fs;
use std::io::{Error, ErrorKind};
use std::path::{Component, Path, PathBuf};

/// The location `path` (relative to `root`, or absolute in either spelling of the root) names, with the file name
/// appended as written: a link there is left to the caller.
///
/// The parent is walked one component at a time from the canonical root (or, for a parent under neither spelling,
/// from the filesystem root), so each folder keeps its on-disk spelling and a symlinked folder is followed. The first
/// link that leads from inside the root to outside it answers outside_root and nothing beyond it is looked at. A
/// dangling link is judged by its own text, never followed: text leading outside the root answers outside_root, any
/// other "is under a dangling symlink: <link>", the link named relative to the canonical root. From the first
/// component that does not exist the rest is appended as written, and a ".." among it is refused. A link that cannot
/// be resolved or read for another reason, or a folder that cannot be canonicalised, is a Disk error on `path`.
pub(crate) fn locate(root: &Path, canonical_root: &Path, path: &Path) -> Result<PathBuf, FilesError> {
    let full = root.join(path);
    let (Some(parent), Some(name)) = (full.parent(), full.file_name()) else {
        return Err(FilesError::refused(path, "has no file name"));
    };
    let (mut location, rest) = match parent.strip_prefix(root).or_else(|_| parent.strip_prefix(canonical_root)) {
        Ok(rest) => (canonical_root.to_path_buf(), rest),
        Err(_) => (PathBuf::new(), parent),
    };
    let mut missing = false;
    for component in rest.components() {
        match (component, missing) {
            (Component::CurDir, _) => {}
            (Component::Normal(part), true) => location.push(part),
            (_, true) => return Err(FilesError::refused(path, "climbs out of its folder with \"..\"")),
            // The location is canonical, so dropping its last part is where the OS would take "..".
            (Component::ParentDir, false) => {
                location.pop();
            }
            (Component::Normal(part), false) => {
                let candidate = location.join(part);
                match descend(root, canonical_root, path, &location, &candidate)? {
                    Some(next) => location = next,
                    None => {
                        location = candidate;
                        missing = true;
                    }
                }
            }
            (other, false) => location.push(other),
        }
    }
    location.push(name);
    Ok(location)
}

/// The canonical location of `candidate`, a child of `location`, or None when nothing is there (or it is under a
/// file); a link leading out of the root, or a dangling one, is the refusal locate gives.
fn descend(
    root: &Path,
    canonical_root: &Path,
    path: &Path,
    location: &Path,
    candidate: &Path,
) -> Result<Option<PathBuf>, FilesError> {
    let disk = |source: Error| FilesError::Disk { path: path.to_path_buf(), action: "resolve", source };
    let Ok(metadata) = fs::symlink_metadata(candidate) else {
        return Ok(None);
    };
    if !metadata.file_type().is_symlink() {
        return fs::canonicalize(candidate).map(Some).map_err(disk);
    }
    match fs::canonicalize(candidate) {
        Ok(target) if location.starts_with(canonical_root) && !target.starts_with(canonical_root) => {
            Err(outside_root(root, canonical_root, path))
        }
        Ok(target) => Ok(Some(target)),
        Err(source) if matches!(source.kind(), ErrorKind::NotFound | ErrorKind::NotADirectory) => {
            let text = fs::read_link(candidate).map_err(disk)?;
            // Joining keeps absolute text as it is and puts relative text beside the link, where the OS reads it.
            if !link_text_location(&location.join(text)).starts_with(canonical_root) {
                return Err(outside_root(root, canonical_root, path));
            }
            let shown = slash_path(candidate.strip_prefix(canonical_root).unwrap_or(candidate));
            Err(FilesError::refused(path, format!("is under a dangling symlink: {shown}")))
        }
        Err(source) => Err(disk(source)),
    }
}

/// Where a dangling link's text leads without following it: its longest existing ancestor canonicalised, then the
/// rest applied by name ("." skipped, ".." dropping the last part).
fn link_text_location(text: &Path) -> PathBuf {
    let (mut location, rest) = text
        .ancestors()
        .find_map(|ancestor| fs::canonicalize(ancestor).ok().map(|canonical| (canonical, ancestor)))
        .map_or((PathBuf::new(), text), |(canonical, ancestor)| {
            (canonical, text.strip_prefix(ancestor).unwrap_or(Path::new("")))
        });
    for component in rest.components() {
        match component {
            Component::Normal(part) => location.push(part),
            Component::ParentDir => {
                location.pop();
            }
            _ => {}
        }
    }
    location
}
