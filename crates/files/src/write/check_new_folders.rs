use super::check_missing_walls::check_missing_walls;
use super::missing_folders::missing_folders;
use super::resolve_target::resolve_target;
use crate::disk::RealDisk;
use crate::FilesError;
use std::path::Path;

pub fn check_new_folders(root: &Path, walls: Option<&str>, path: &Path) -> Result<(), FilesError> {
    let target = resolve_target(&RealDisk, root, walls, path, false)?;
    let (missing, file_met) = missing_folders(&RealDisk, path, &target)?;
    if file_met {
        return Ok(());
    }
    check_missing_walls(&RealDisk, root, walls, path, &missing)
}
