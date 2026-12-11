//! slash_path: a repository-relative path as text with "/" separators, the form every answer names a path in.

use std::path::{Component, Path};

/// Joins the path's names with "/" whatever the platform's separator, skipping "." parts; nothing left gives ".".
/// A path that climbs ("..") or is absolute (a root or a drive prefix) is not repository-relative, so it is
/// returned as given.
pub(crate) fn slash_path(relative: &Path) -> String {
    let mut parts = Vec::new();
    for component in relative.components() {
        match component {
            Component::Normal(part) => parts.push(part.to_string_lossy()),
            Component::CurDir => {}
            Component::ParentDir | Component::RootDir | Component::Prefix(_) => return relative.display().to_string(),
        }
    }
    if parts.is_empty() {
        ".".to_string()
    } else {
        parts.join("/")
    }
}
