//! locate: the location a repository path names, found by walking its parent folders down from the root.
//!
//! It reads the disk, so it has no sibling unit test (rule 11): the target refusal rows and the resolve_path tests in
//! src/integration answer for it.

use super::link_text_location::link_text_location;
use super::outside_root::outside_root;
use crate::error::slash_path;
use crate::FilesError;
use std::fs;
use std::path::{Component, Path, PathBuf};

/// The location `path` (relative to `root`, or absolute in either spelling of the root) names, with the file name
/// appended as written: a link there is left to the caller.
///
/// The parent is walked one component at a time from the canonical root (or, for a parent under neither spelling,
/// from the filesystem root), so each folder keeps its on-disk spelling and a symlinked folder is followed. The first
/// step that takes the walk from inside the canonical root to outside it, a ".." at the root or a link whose target is
/// outside, answers outside_root and nothing beyond it is looked at. A link that does not resolve, for any reason, is
/// judged by its text with the text's ancestors canonicalised, only the link itself not followed: text leading outside
/// the root answers outside_root, any other "is under a dangling symlink: <link>", the link named relative to the
/// canonical root. Met while the walk is outside the canonical root, such a link answers outside_root without being
/// read. The walk stops at a file (or a link to one), at the first component that does not exist and at one that
/// is not a link and cannot be canonicalised: the rest is appended as written, and a ".." among it is refused. A link
/// whose text cannot be read is a Disk error on `path`.
pub(crate) fn locate(root: &Path, canonical_root: &Path, path: &Path) -> Result<PathBuf, FilesError> {
    let full = root.join(path);
    let (Some(parent), Some(name)) = (full.parent(), full.file_name()) else {
        return Err(FilesError::refused(path, "has no file name"));
    };
    let (mut location, rest) = match parent.strip_prefix(root).or_else(|_| parent.strip_prefix(canonical_root)) {
        Ok(rest) => (canonical_root.to_path_buf(), rest),
        Err(_) => (PathBuf::new(), parent),
    };
    let mut stopped = false;
    for component in rest.components() {
        match (component, stopped) {
            (Component::CurDir, _) => {}
            (Component::Normal(part), true) => location.push(part),
            (_, true) => return Err(FilesError::refused(path, "climbs out of its folder with \"..\"")),
            // Only a ".." at the canonical root itself takes a canonical location from inside the root to outside.
            (Component::ParentDir, false) if location == canonical_root => {
                return Err(outside_root(root, canonical_root, path));
            }
            // The location is a canonical folder, so dropping its last part is where the OS would take "..".
            (Component::ParentDir, false) => {
                location.pop();
            }
            (Component::Normal(part), false) => {
                (location, stopped) = descend(root, canonical_root, path, &location, &location.join(part))?;
            }
            (other, false) => location.push(other),
        }
    }
    location.push(name);
    Ok(location)
}

/// Where the walk is after stepping from `location` to its child `candidate`, and whether it stops there: it goes on
/// only into a canonical folder. It stops at `candidate` when nothing is there, or it is not a link and cannot be
/// canonicalised, and at
/// the canonical file when it is a file or a link to one. A link leading out of the root, or one that does not
/// resolve, is the refusal locate gives.
fn descend(
    root: &Path,
    canonical_root: &Path,
    path: &Path,
    location: &Path,
    candidate: &Path,
) -> Result<(PathBuf, bool), FilesError> {
    let Ok(metadata) = fs::symlink_metadata(candidate) else {
        return Ok((candidate.to_path_buf(), true));
    };
    let inside = location.starts_with(canonical_root);
    match fs::canonicalize(candidate) {
        Ok(target) if metadata.file_type().is_symlink() && inside && !target.starts_with(canonical_root) => {
            Err(outside_root(root, canonical_root, path))
        }
        Ok(target) => {
            let stop = !target.is_dir();
            Ok((target, stop))
        }
        Err(_) if !metadata.file_type().is_symlink() => Ok((candidate.to_path_buf(), true)),
        Err(_) if !inside => Err(outside_root(root, canonical_root, path)),
        // A loop, a missing target and a denied one are all answered as dangling, by where the link's text leads.
        Err(_) => {
            link_text_location(root, canonical_root, path, candidate)?;
            let shown = slash_path(candidate.strip_prefix(canonical_root).unwrap_or(candidate));
            Err(FilesError::refused(path, format!("is under a dangling symlink: {shown}")))
        }
    }
}
