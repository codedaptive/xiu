//! check_batch_path: refuse a batch path that is absolute, climbs with `..`, or names no file; lexical, reads no disk.

use crate::FilesError;
use std::path::{Component, Path};

pub(crate) fn check_batch_path(path: &Path) -> Result<(), FilesError> {
    let components: Vec<Component> = path.components().collect();
    let reason = if components.iter().any(|part| matches!(part, Component::RootDir | Component::Prefix(_))) {
        "is absolute; a batch path is relative to the repository root"
    } else if components.contains(&Component::ParentDir) {
        "has a .. component; a batch path stays inside the repository"
    } else if !components.iter().any(|part| matches!(part, Component::Normal(_))) {
        "names no file; a batch path names a file inside the repository"
    } else {
        return Ok(());
    };
    Err(FilesError::Refused { path: path.to_path_buf(), reason: reason.to_string() })
}
