use super::delete_file::delete_file;
use super::prepare_target::prepare_target;
use super::rekey_error::rekey_error;
use super::target_op::TargetOp;
use crate::disk::Disk;
use crate::FilesError;
use std::path::Path;

pub(crate) fn delete_file_within_on(
    disk: &dyn Disk,
    root: &Path,
    walls: Option<&str>,
    path: &Path,
) -> Result<(), FilesError> {
    let (location, _) = prepare_target(disk, root, walls, path, TargetOp::Delete)?;
    delete_file(disk, &location).map_err(|err| rekey_error(path, err))
}
