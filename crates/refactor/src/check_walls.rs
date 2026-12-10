//! The zone-walls check: the one place the CODETEAM_ZONE_WALLS format and its refusal text live.

use crate::WallsVerdict;

/// Decides whether every path lies inside the zone walls.
///
/// `walls` is the value of CODETEAM_ZONE_WALLS, passed in by the caller (this function never reads the
/// environment): repo-relative folders separated by ':'. `None`, an empty value, or one whose segments are all
/// empty sets no walls, and every path is allowed. The rules:
/// - empty colon segments are ignored;
/// - '/' and '\\' are both separators on every OS, so every platform gives the same answer;
/// - empty and "." components are dropped, and ".." removes the component before it;
/// - a path that climbs out of the repo with "..", or is absolute (a leading '/' or '\\', or a drive prefix
///   such as `C:`), is outside; a wall like that covers nothing;
/// - a wall of "." (or "./") covers the whole repo;
/// - a path is inside a wall when it starts with all of the wall's whole components, so `crates/ref` does not
///   cover `crates/refactor/x.rs`.
///
/// The verdict is `Refused` for the first path, in input order, that is inside no wall.
pub fn check_walls<S: AsRef<str>>(walls: Option<&str>, paths: &[S]) -> WallsVerdict {
    let segments: Vec<&str> = walls
        .unwrap_or("")
        .split(':')
        .filter(|segment| !segment.is_empty())
        .collect();
    if segments.is_empty() {
        return WallsVerdict::Allowed;
    }
    let walls: Vec<Vec<&str>> = segments.into_iter().filter_map(components).collect();
    let outside = paths.iter().map(AsRef::as_ref).find(|path| {
        !components(path)
            .is_some_and(|parts| walls.iter().any(|wall| parts.starts_with(wall)))
    });
    match outside {
        None => WallsVerdict::Allowed,
        Some(path) => WallsVerdict::Refused {
            path: path.to_string(),
            reason: format!("outside the zone walls: {path}"),
        },
    }
}

/// The normalised components of a repo-relative path, or `None` when it is absolute or climbs out of the repo.
fn components(path: &str) -> Option<Vec<&str>> {
    if is_absolute(path) {
        return None;
    }
    let mut parts = Vec::new();
    for part in path.split(['/', '\\']) {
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

/// A leading separator or a drive prefix (an ASCII letter then ':').
fn is_absolute(path: &str) -> bool {
    match path.as_bytes() {
        [b'/' | b'\\', ..] => true,
        [letter, b':', ..] => letter.is_ascii_alphabetic(),
        _ => false,
    }
}
