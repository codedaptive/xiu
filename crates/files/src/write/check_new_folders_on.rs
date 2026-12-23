use super::check_missing_walls::check_missing_walls;
use super::missing_folders::missing_folders;
use super::resolve_target::resolve_target;
use crate::disk::Disk;
use crate::FilesError;
use std::path::Path;

pub fn check_new_folders_on(
    disk: &dyn Disk, root: &Path, walls: Option<&str>, path: &Path,
) -> Result<(), FilesError> {
    let target = resolve_target(disk, root, walls, path, false)?;
    let (missing, file_met) = missing_folders(disk, path, &target)?;
    if file_met {
        return Ok(());
    }
    check_missing_walls(disk, root, walls, path, &missing)
}
