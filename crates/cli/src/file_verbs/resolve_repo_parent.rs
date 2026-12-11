use super::slashed_path::slashed_path;
use super::{normalise_repo_path, plain_path};
use files::FilesError;
use std::path::{Path, PathBuf};

/// A path resolved in the repository `repo` up to its folder: the normalised relative path with forward slashes, for
/// the answer and for Ting, and the absolute location (the parent folder's canonical path joined with the file name,
/// with Windows' verbatim prefix removed). What is at that location, a link included, is not looked at. A folder that
/// does not exist is let through when `files::resolve_path` places it inside the repository, the location then being
/// the repository's canonical path joined with the relative path; the caller checks that path before reading it.
/// Refused with a one-sentence reason when `normalise_repo_path` refuses the path, when the repository cannot be read,
/// when the folder's canonical path is outside the repository's (a symlinked folder leading out), when its deepest
/// existing folder lies outside the repository once the links on the way are followed (a folder link leading out), or
/// when `resolve_path` refuses it for another reason (a dangling folder link), passing its reason through.
pub fn resolve_repo_parent(repo: &Path, path: &str) -> Result<(String, PathBuf), String> {
    let relative = normalise_repo_path(path)?;
    // normalise_repo_path keeps at least one plain component, so the last one is the file name.
    let name = relative.file_name().ok_or_else(|| format!("`{path}` does not end in a file name."))?;
    let folder = relative.parent().unwrap_or(Path::new(""));
    let repo = std::fs::canonicalize(repo)
        .map_err(|error| format!("The repository {} cannot be read: {error}.", repo.display()))?;
    let Ok(parent) = std::fs::canonicalize(repo.join(folder)) else {
        return match files::resolve_path(&repo, None, &relative, false) {
            Ok(_) => Ok((slashed_path(&relative), plain_path(repo.join(&relative), cfg!(windows)))),
            Err(FilesError::Refused { reason, .. }) if reason.starts_with("outside the repository root") => {
                Err(format!("`{path}` leads out of the repository."))
            }
            Err(FilesError::Refused { reason, .. }) => Err(format!("`{path}` {reason}.")),
            Err(error) => Err(format!("{error}.")),
        };
    };
    if !parent.starts_with(&repo) {
        return Err(format!("`{path}` leads out of the repository."));
    }
    Ok((slashed_path(&relative), plain_path(parent.join(name), cfg!(windows))))
}
