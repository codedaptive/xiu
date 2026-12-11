use std::path::{Component, Path, PathBuf};

/// A file path as given to a file verb, made relative to the repository by its text alone (nothing on disk is
/// read): `.` is dropped. Refused with a one-sentence reason naming the path as given: an empty path, an absolute
/// one (a root, or a Windows drive or `\` root on any platform, so the answer does not depend on where it runs),
/// one whose `..` parts climb above the root, any other path with a `..` part, and one that names the repository
/// itself.
pub fn normalise_repo_path(path: &str) -> Result<PathBuf, String> {
    if path.is_empty() {
        return Err("The path is empty; give a file path relative to the repository.".to_string());
    }
    if is_absolute_anywhere(path) {
        return Err(format!("`{path}` is an absolute path; give a file path relative to the repository."));
    }
    let mut parts: Vec<&std::ffi::OsStr> = Vec::new();
    let mut depth = 0usize;
    let mut has_dotdot = false;
    for component in Path::new(path).components() {
        match component {
            Component::Normal(part) => {
                parts.push(part);
                depth += 1;
            }
            Component::ParentDir => {
                let Some(up) = depth.checked_sub(1) else {
                    return Err(format!("`{path}` leads out of the repository."));
                };
                depth = up;
                has_dotdot = true;
            }
            // `.`; a root or a drive prefix was refused above, before the path was split.
            Component::CurDir | Component::RootDir | Component::Prefix(_) => {}
        }
    }
    if has_dotdot {
        return Err(format!("`{path}` has a `..` part; give the path from the repository root without one."));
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
