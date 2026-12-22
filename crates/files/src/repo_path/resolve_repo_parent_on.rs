use super::{leads_out_reason, normalise_repo_path, plain_path};
use crate::error::slash_path;
use crate::{Disk, FilesError};
use std::path::{Path, PathBuf};

pub fn resolve_repo_parent_on(
    disk: &dyn Disk,
    repo: &Path,
    path: &str,
) -> Result<(String, PathBuf), String> {
    let relative = normalise_repo_path(path)?;
    let folder = relative.parent().unwrap_or(Path::new(""));
    let repo = disk.canonicalize(repo)
        .map_err(|error| format!("The repository {} cannot be read: {error}.", repo.display()))?;
    let Ok(parent) = disk.canonicalize(&repo.join(folder)) else {
        return match crate::resolve_path_on(disk, &repo, None, &relative, false) {
            Ok(_) => Ok((slash_path(&relative), plain_path(repo.join(&relative), cfg!(windows)))),
            Err(error) if error.is_outside_root() => Err(leads_out_reason(path)),
            Err(error @ FilesError::Refused { .. }) => Err(error.to_string()),
            Err(error) => Err(format!("{error}.")),
        };
    };
    if !parent.starts_with(&repo) {
        return Err(leads_out_reason(path));
    }
    let mut location = parent;
    location.extend(relative.file_name());
    Ok((slash_path(&relative), plain_path(location, cfg!(windows))))
}
