use super::climb_up::climb_up;
use super::link_text_location::link_text_location;
use super::outside_root::outside_root;
use crate::disk::{Disk, EntryKind};
use crate::error::slash_path;
use crate::{FilesError, RefusedWhy};
use std::path::{Component, Path, PathBuf};

pub(crate) fn locate(
    disk: &dyn Disk,
    root: &Path,
    canonical_root: &Path,
    path: &Path,
) -> Result<PathBuf, FilesError> {
    let full = root.join(path);
    let (Some(parent), Some(name)) = (full.parent(), full.file_name()) else {
        return Err(FilesError::refused_as(path, "has no file name", RefusedWhy::Other));
    };
    let (mut location, rest, mut spelled) =
        match parent.strip_prefix(root).or_else(|_| parent.strip_prefix(canonical_root)) {
            Ok(rest) => (canonical_root.to_path_buf(), rest, Some(PathBuf::new())),
            Err(_) => (PathBuf::new(), parent, None),
        };
    let mut stopped = false;
    for component in rest.components() {
        if let Some(spelled) = spelled.as_mut() {
            spelled.push(component);
        }
        match (component, stopped) {
            (Component::CurDir, _) => {}
            (Component::Normal(part), true) => location.push(part),
            (_, true) => return Err(FilesError::refused_as(
                path,
                "climbs out of its folder with \"..\"",
                RefusedWhy::Other,
            )),
            (Component::ParentDir, false) => climb_up(root, canonical_root, path, &mut location)?,
            (Component::Normal(part), false) => {
                (location, stopped) =
                    descend(disk, root, canonical_root, path, &location, &location.join(part), spelled.as_deref())?;
            }
            (other, false) => location.push(other),
        }
    }
    location.push(name);
    Ok(location)
}

fn descend(
    disk: &dyn Disk,
    root: &Path,
    canonical_root: &Path,
    path: &Path,
    location: &Path,
    candidate: &Path,
    spelled: Option<&Path>,
) -> Result<(PathBuf, bool), FilesError> {
    let Ok(entry) = disk.symlink_metadata(candidate) else {
        return Ok((candidate.to_path_buf(), true));
    };
    let inside = location.starts_with(canonical_root);
    match disk.canonicalize(candidate) {
        Ok(target) if entry.kind == EntryKind::Symlink && inside && !target.starts_with(canonical_root) => {
            Err(outside_root(root, canonical_root, path))
        }
        Ok(target) => {
            let stop = !disk.metadata(&target).is_ok_and(|entry| entry.kind == EntryKind::Dir);
            Ok((target, stop))
        }
        Err(_) if entry.kind != EntryKind::Symlink => Ok((candidate.to_path_buf(), true)),
        Err(_) if !inside => Err(outside_root(root, canonical_root, path)),
        Err(_) => {
            link_text_location(disk, root, canonical_root, path, candidate)?;
            let shown = slash_path(spelled.unwrap_or(candidate.strip_prefix(canonical_root).unwrap_or(candidate)));
            Err(FilesError::refused_as(path, format!("is under a dangling symlink: {shown}"), RefusedWhy::Link))
        }
    }
}
