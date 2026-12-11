use super::resolve_repo_parent;
use std::path::{Path, PathBuf};

/// A file verb's path resolved in the repository `repo`: `resolve_repo_parent`'s answer (the relative path with
/// forward slashes, and the absolute target to read and write), refused for the same reasons, and also refused when
/// the target is itself a link whose canonical path is outside the repository's or cannot be resolved (a dangling
/// link).
pub fn resolve_repo_path(repo: &Path, path: &str) -> Result<(String, PathBuf), String> {
    let (relative, target) = resolve_repo_parent(repo, path)?;
    let repo = std::fs::canonicalize(repo)
        .map_err(|error| format!("The repository {} cannot be read: {error}.", repo.display()))?;
    check_link(&repo, &target, path)?;
    Ok((relative, target))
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
