use super::normalise_repo_path;
use std::path::{Path, PathBuf};

/// A file verb's path resolved in the repository `repo`: the normalised relative path with forward slashes, for
/// the answer and for Ting, and the absolute target to read and write (the parent folder's canonical path joined
/// with the file name). Refused with a one-sentence reason when `normalise_repo_path` refuses the path, when its
/// folder does not exist, when the folder's canonical path is outside the repository's (a symlinked folder
/// leading out), or when the target is itself a link whose canonical path is outside the repository's or cannot
/// be resolved (a dangling link).
pub fn resolve_repo_path(repo: &Path, path: &str) -> Result<(String, PathBuf), String> {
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
    let target = parent.join(name);
    check_link(&repo, &target, path)?;
    Ok((slashed(&relative), target))
}

/// Refuses `target` when it is a link leading out of `repo` or one that cannot be resolved; anything that is not a
/// link (a regular file, or nothing yet) passes.
fn check_link(repo: &Path, target: &Path, path: &str) -> Result<(), String> {
    if !std::fs::symlink_metadata(target).is_ok_and(|meta| meta.file_type().is_symlink()) {
        return Ok(());
    }
    let linked = std::fs::canonicalize(target)
        .map_err(|_| format!("`{path}` is a link that cannot be resolved."))?;
    if !linked.starts_with(repo) {
        return Err(format!("`{path}` leads out of the repository."));
    }
    Ok(())
}

fn slashed(path: &Path) -> String {
    let parts: Vec<_> = path.iter().map(|part| part.to_string_lossy()).collect();
    parts.join("/")
}
