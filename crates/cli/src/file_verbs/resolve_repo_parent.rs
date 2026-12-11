use super::normalise_repo_path;
use std::path::{Path, PathBuf};

/// A path resolved in the repository `repo` up to its folder: the normalised relative path with forward slashes, for
/// the answer and for Ting, and the absolute location (the parent folder's canonical path joined with the file name).
/// What is at that location, a link included, is not looked at. Refused with a one-sentence reason when
/// `normalise_repo_path` refuses the path, when the repository cannot be read, when its folder does not exist, or
/// when the folder's canonical path is outside the repository's (a symlinked folder leading out).
pub fn resolve_repo_parent(repo: &Path, path: &str) -> Result<(String, PathBuf), String> {
    let relative = normalise_repo_path(path)?;
    // normalise_repo_path keeps at least one plain component, so the last one is the file name.
    let name = relative.file_name().ok_or_else(|| format!("`{path}` does not end in a file name."))?;
    let folder = relative.parent().unwrap_or(Path::new(""));
    let repo = std::fs::canonicalize(repo)
        .map_err(|error| format!("The repository {} cannot be read: {error}.", repo.display()))?;
    let parent = std::fs::canonicalize(repo.join(folder))
        .map_err(|_| format!("The folder `{}` of `{path}` does not exist in the repository.", slashed(folder)))?;
    if !parent.starts_with(&repo) {
        return Err(format!("`{path}` leads out of the repository."));
    }
    Ok((slashed(&relative), parent.join(name)))
}

fn slashed(path: &Path) -> String {
    let parts: Vec<_> = path.iter().map(|part| part.to_string_lossy()).collect();
    parts.join("/")
}
