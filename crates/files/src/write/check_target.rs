use super::check_target_on;
use super::target_op::TargetOp;
use crate::disk::RealDisk;
use crate::FilesError;
use std::path::Path;

pub fn check_target(root: &Path, walls: Option<&str>, path: &Path, op: TargetOp) -> Result<(), FilesError> {
    check_target_on(&RealDisk, root, walls, path, op)
}
