use std::path::Path;

/// `path` as text with its components joined by "/", the form a repository-relative path takes in answers and for
/// Ting on every platform.
pub fn slashed_path(path: &Path) -> String {
    let parts: Vec<_> = path.iter().map(|part| part.to_string_lossy()).collect();
    parts.join("/")
}
