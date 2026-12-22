use super::{leads_out_reason, normalise_repo_path, plain_path};
use crate::error::slash_path;
use crate::Disk;
use std::path::{Path, PathBuf};

pub fn resolve_repo_path_on(
    disk: &dyn Disk,
    repo: &Path,
    path: &str,
) -> Result<(String, PathBuf), String> {
    let relative = normalise_repo_path(path)?;
    let repo = disk.canonicalize(repo)
        .map_err(|error| format!("The repository {} cannot be read: {error}.", repo.display()))?;
    let target = match crate::resolve_path_on(disk, &repo, None, &relative, false) {
        Ok(location) => {
            crate::resolve_path_on(disk, &repo, None, &relative, true).map_err(|error| {
                if error.is_outside_root() {
                    leads_out_reason(path)
                } else {
                    format!("`{path}` is a link that cannot be resolved.")
                }
            })?;
            location
        }
        Err(error) if error.is_outside_root() => return Err(leads_out_reason(path)),
        Err(_) => repo.join(&relative),
    };
    Ok((slash_path(&relative), plain_path(target, cfg!(windows))))
}
