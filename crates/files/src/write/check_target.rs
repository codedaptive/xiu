use super::prepare_target::prepare_target;
use super::target_op::TargetOp;
use crate::disk::RealDisk;
use crate::FilesError;
use std::path::Path;

pub fn check_target(root: &Path, walls: Option<&str>, path: &Path, op: TargetOp) -> Result<(), FilesError> {
    prepare_target(&RealDisk, root, walls, path, op).map(drop)
}
