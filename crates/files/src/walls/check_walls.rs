//! The zone-walls check: the CODETEAM_ZONE_WALLS format and its refusal text, for the `_within` writes and callers.

use crate::FilesError;
use std::path::PathBuf;

/// Decides whether every path lies inside the zone walls.
///
/// `walls` is the value of CODETEAM_ZONE_WALLS, passed in by the caller (this function never reads the
/// environment): repo-relative folders separated by ':'. `None`, an empty value, or one whose segments are all
/// empty sets no walls, and every path is allowed. The rules:
/// - empty colon segments are ignored;
/// - a drive-prefixed wall such as `C:\x` stays one wall and covers nothing: a one-letter segment followed by
///   a segment starting with '/' or '\' is read as a drive prefix on every OS, so `a:b` is still the two walls
///   `a` and `b`, while `a:/b` is one drive wall; that refuses more than the two folders would, which is the
///   intent;
/// - '/' is a separator on every OS; '\' is one only on Windows, elsewhere it is part of a name, so the verdict
///   matches the file the OS writes;
/// - empty and "." components are dropped, and ".." removes the component before it;
/// - a path that climbs out of the repo with "..", or is absolute (a leading '/' or '\', or a drive prefix
///   such as `C:`), is outside on every OS; a wall like that covers nothing. Off Windows this refuses names that
///   start with '\' or `X:`, the safe side;
/// - a wall of "." (or "./") covers the whole repo;
/// - a path is inside a wall when it starts with all of the wall's whole components, so `crates/ref` does not
///   cover `crates/refactor/x.rs`.
///
/// Every path inside the walls is `Ok(())`. Otherwise the answer is `FilesError::Refused` for the first path, in
/// input order, that is inside no wall, with the reason `outside the zone walls: <path>`.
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
        Some(path) => Err(FilesError::Refused {
            path: PathBuf::from(path),
            reason: format!("outside the zone walls: {path}"),
        }),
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

/// A leading '/' or '\', or a drive prefix (an ASCII letter then ':'), on every OS.
fn is_absolute(path: &str) -> bool {
    match path.as_bytes() {
        [b'/' | b'\\', ..] => true,
        [letter, b':', ..] => letter.is_ascii_alphabetic(),
        _ => false,
    }
}
