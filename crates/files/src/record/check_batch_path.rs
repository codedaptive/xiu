use crate::{FilesError, RefusedWhy};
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
    Err(FilesError::refused_as(path, reason, RefusedWhy::RecordPath))
}
