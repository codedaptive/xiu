use super::{normalise_repo_path, plain_path};
use super::slashed_path::slashed_path;
use std::path::{Path, PathBuf};

/// A file verb's path resolved in the repository `repo`: the normalised relative path with forward slashes, and the
/// absolute target to read and write (the folder's canonical path joined with the file name, with Windows' verbatim
/// prefix removed). A folder that does not exist yet passes: the files crate makes it on the write, or refuses a
/// parent that is a file and a folder outside the walls. Refused with a one-sentence reason when `normalise_repo_path`
/// refuses the path, when the repository cannot be read, when the existing part of the folder leads out of the
/// repository (a symlinked folder), and when the target is itself a link whose canonical path is outside the
/// repository's or cannot be resolved (a dangling link).
pub fn resolve_repo_path(repo: &Path, path: &str) -> Result<(String, PathBuf), String> {
    let relative = normalise_repo_path(path)?;
    // normalise_repo_path keeps at least one plain component, so the last one is the file name.
    let name = relative.file_name().ok_or_else(|| format!("`{path}` does not end in a file name."))?;
    let repo = std::fs::canonicalize(repo)
        .map_err(|error| format!("The repository {} cannot be read: {error}.", repo.display()))?;
    let folder = canonical_folder(&repo, relative.parent().unwrap_or(Path::new("")));
    if !folder.starts_with(&repo) {
        return Err(format!("`{path}` leads out of the repository."));
    }
    let target = folder.join(name);
    check_link(&repo, &target, path)?;
    Ok((slashed_path(&relative), plain_path(target, cfg!(windows))))
}

/// `folder` under the canonical `repo`, with its deepest existing ancestor canonicalised and the missing rest joined
/// on as written. The walk ends at the empty ancestor, the repository itself, which canonicalises.
fn canonical_folder(repo: &Path, folder: &Path) -> PathBuf {
    folder
        .ancestors()
        .find_map(|ancestor| {
            let found = std::fs::canonicalize(repo.join(ancestor)).ok()?;
            Some(found.join(folder.strip_prefix(ancestor).ok()?))
        })
        .unwrap_or_else(|| repo.join(folder))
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
