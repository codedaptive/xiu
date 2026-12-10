use crate::file_verbs::normalise_repo_path;
use std::path::Path;

/// A `move_file` destination resolved in the repository `repo`: the normalised relative path with forward slashes.
/// Its folder need not exist (the files crate creates it). Refused with a one-sentence reason when
/// `normalise_repo_path` refuses it, when the nearest part of it that exists leads out of the repository once its
/// links are followed, or when the repository cannot be read.
pub fn resolve_destination(repo: &Path, destination: &str) -> Result<String, String> {
    let relative = normalise_repo_path(destination)?;
    let repo = std::fs::canonicalize(repo)
        .map_err(|error| format!("The repository {} cannot be read: {error}.", repo.display()))?;
    let out = || format!("`{destination}` leads out of the repository.");
    // The destination itself counts when it is a link, even a dangling one, so a link out is refused.
    let target = repo.join(&relative);
    let existing = target.ancestors().find(|path| std::fs::symlink_metadata(path).is_ok()).ok_or_else(out)?;
    let resolved = std::fs::canonicalize(existing).map_err(|_| out())?;
    if !resolved.starts_with(&repo) {
        return Err(out());
    }
    let parts: Vec<_> = relative.iter().map(|part| part.to_string_lossy()).collect();
    Ok(parts.join("/"))
}
