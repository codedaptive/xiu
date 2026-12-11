use super::{normalise_repo_path, plain_path, slashed_path};
use files::FilesError;
use std::path::{Path, PathBuf};

/// A path resolved in the repository `repo` up to its folder: the normalised relative path with forward slashes, for
/// the answer and for Ting, and the absolute location (the parent folder's canonical path joined with the file name,
/// with Windows' verbatim prefix removed). What is at that location, a link included, is not looked at. A folder that
/// does not exist is placed by `files::resolve_path` walking from the repository root; when it lies inside, the
/// location is the repository's canonical path joined with the relative path, and the caller checks that path before
/// reading it. Refused with a one-sentence reason when `normalise_repo_path` refuses the path, when the repository
/// cannot be read, or when the folder leads out of the repository ("leads out of the repository"): an existing folder
/// whose canonical path is outside, or a folder link on the walk whose text leads out, dangling beyond it or not. A
/// looping, denied or dangling folder link answers files' own refusal ("<path>: <reason>"), passed through; any other
/// error is its text with a full stop.
pub fn resolve_repo_parent(repo: &Path, path: &str) -> Result<(String, PathBuf), String> {
    let relative = normalise_repo_path(path)?;
    let folder = relative.parent().unwrap_or(Path::new(""));
    let repo = std::fs::canonicalize(repo)
        .map_err(|error| format!("The repository {} cannot be read: {error}.", repo.display()))?;
    let Ok(parent) = std::fs::canonicalize(repo.join(folder)) else {
        return match files::resolve_path(&repo, None, &relative, false) {
            Ok(_) => Ok((slashed_path(&relative), plain_path(repo.join(&relative), cfg!(windows)))),
            Err(error) if error.is_outside_root() => {
                Err(format!("`{path}` leads out of the repository."))
            }
            Err(error @ FilesError::Refused { .. }) => Err(error.to_string()),
            Err(error) => Err(format!("{error}.")),
        };
    };
    if !parent.starts_with(&repo) {
        return Err(format!("`{path}` leads out of the repository."));
    }
    // normalise_repo_path keeps at least one plain component, so the last one is the file name and is always there.
    let mut location = parent;
    location.extend(relative.file_name());
    Ok((slashed_path(&relative), plain_path(location, cfg!(windows))))
}
