use crate::Disk;
use std::path::{Path, PathBuf};

pub(crate) fn canonical_repo(disk: &dyn Disk, repo: &Path) -> Result<PathBuf, String> {
    disk.canonicalize(repo)
        .map_err(|error| format!("The repository {} cannot be read: {error}.", repo.display()))
}
