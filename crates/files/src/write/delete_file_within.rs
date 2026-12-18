use super::delete_file::delete_file;
use super::prepare_target::prepare_target;
use super::rekey_error::rekey_error;
use super::target_op::TargetOp;
use crate::disk::RealDisk;
use crate::FilesError;
use std::path::Path;

pub fn delete_file_within(root: &Path, walls: Option<&str>, path: &Path) -> Result<(), FilesError> {
    let (location, _) = prepare_target(&RealDisk, root, walls, path, TargetOp::Delete)?;
    delete_file(&location).map_err(|err| rekey_error(path, err))
}
