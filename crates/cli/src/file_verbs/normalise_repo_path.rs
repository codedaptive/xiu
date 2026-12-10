use std::path::{Component, Path, PathBuf};

/// A file path as given to a file verb, made relative to the repository by its text alone (nothing on disk is
/// read): `.` is dropped and `a/../b` folds to `b`. Refused with a one-sentence reason naming the path as given:
/// an empty path, an absolute one (a root, or a Windows drive or `\` root on any platform, so the answer does not
/// depend on where it runs), one whose `..` leads out of the repository, and one that names the repository itself.
pub fn normalise_repo_path(path: &str) -> Result<PathBuf, String> {
    if path.is_empty() {
        return Err("The path is empty; give a file path relative to the repository.".to_string());
    }
    if is_absolute_anywhere(path) {
        return Err(format!("`{path}` is an absolute path; give a file path relative to the repository."));
    }
    let mut parts: Vec<&std::ffi::OsStr> = Vec::new();
    for component in Path::new(path).components() {
        match component {
            Component::Normal(part) => parts.push(part),
            Component::ParentDir => {
                if parts.pop().is_none() {
                    return Err(format!("`{path}` leads out of the repository."));
                }
            }
            // `.`; a root or a drive prefix was refused above, before the path was split.
            Component::CurDir | Component::RootDir | Component::Prefix(_) => {}
        }
    }
    if parts.is_empty() {
        return Err(format!("`{path}` names the repository itself, not a file in it."));
    }
    Ok(parts.iter().collect())
}

fn is_absolute_anywhere(path: &str) -> bool {
    let bytes = path.as_bytes();
    let drive = bytes.len() >= 2 && bytes[0].is_ascii_alphabetic() && bytes[1] == b':';
    drive || path.starts_with('/') || path.starts_with('\\')
}
