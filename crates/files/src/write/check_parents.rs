use super::check_missing_walls::check_missing_walls;
use super::missing_folders::missing_folders;
use super::target_op::TargetOp;
use super::under_a_file::UNDER_A_FILE;
use crate::disk::Disk;
use crate::{FilesError, RefusedWhy};
use std::path::{Path, PathBuf};

pub(crate) fn check_parents(
    disk: &dyn Disk,
    root: &Path,
    walls: Option<&str>,
    path: &Path,
    target: &Path,
    op: TargetOp,
) -> Result<Vec<PathBuf>, FilesError> {
    let (missing, file_met) = missing_folders(disk, path, target)?;
    if file_met {
        return Err(FilesError::refused_as(path, UNDER_A_FILE, RefusedWhy::Other));
    }
    if op != TargetOp::Delete {
        check_missing_walls(disk, root, walls, path, &missing)?;
    }
    Ok(missing)
}
