use super::prepare_target::prepare_target;
use super::target_op::TargetOp;
use crate::disk::Disk;
use crate::FilesError;
use std::path::Path;

pub fn check_target_on(
    disk: &dyn Disk, root: &Path, walls: Option<&str>, path: &Path, op: TargetOp,
) -> Result<(), FilesError> {
    prepare_target(disk, root, walls, path, op).map(drop)
}
