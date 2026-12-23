use super::is_absolute;
use crate::{FilesError, RefusedWhy};
use std::path::Path;

pub fn check_walls<S: AsRef<str>>(walls: Option<&str>, paths: &[S]) -> Result<(), FilesError> {
    let segments = wall_segments(walls.unwrap_or(""));
    if segments.is_empty() {
        return Ok(());
    }
    let walls: Vec<Vec<&str>> = segments.into_iter().filter_map(components).collect();
    let outside = paths.iter().map(AsRef::as_ref).find(|path| {
        !components(path)
            .is_some_and(|parts| walls.iter().any(|wall| parts.starts_with(wall)))
    });
    match outside {
        None => Ok(()),
        Some(path) => Err(FilesError::refused_as(
            Path::new(path),
            format!("outside the zone walls: {path}"),
            RefusedWhy::OutsideWalls,
        )),
    }
}

/// The non-empty ':' segments of the walls value, with a drive prefix (one ASCII letter, then a segment starting
/// with '/' or '\', on every OS) kept joined to the rest of its wall.
fn wall_segments(value: &str) -> Vec<&str> {
    let mut segments = Vec::new();
    let mut start = 0;
    for (index, _) in value.match_indices(':') {
        let segment = &value[start..index];
        let drive = matches!(segment.as_bytes(), [letter] if letter.is_ascii_alphabetic());
        // `a:/b` reads as one drive wall, which covers nothing: refusing more than the folders `a` and `/b`
        // would is the intent.
        if drive && value[index + 1..].starts_with(['/', '\\']) {
            continue;
        }
        segments.push(segment);
        start = index + 1;
    }
    segments.push(&value[start..]);
    segments.retain(|segment| !segment.is_empty());
    segments
}

/// The normalised components of a repo-relative path, or `None` when it is absolute or climbs out of the repo.
fn components(path: &str) -> Option<Vec<&str>> {
    if is_absolute(path) {
        return None;
    }
    let mut parts = Vec::new();
    for part in path.split(is_separator) {
        match part {
            "" | "." => {}
            ".." => {
                parts.pop()?;
            }
            _ => parts.push(part),
        }
    }
    Some(parts)
}

/// '/' on every OS; '\' only on Windows, since elsewhere the OS writes it as part of a name.
fn is_separator(c: char) -> bool {
    c == '/' || (cfg!(windows) && c == '\\')
}
