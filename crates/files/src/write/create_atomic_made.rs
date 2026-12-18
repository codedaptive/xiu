use super::create_atomic::create_atomic;
use super::prepare_target::prepare_target;
use super::rekey_error::rekey_error;
use super::target_op::TargetOp;
use super::write_with_parents;
use crate::disk::Disk;
use crate::FilesError;
use std::path::{Path, PathBuf};

pub(crate) fn create_atomic_made(
    disk: &dyn Disk,
    root: &Path,
    walls: Option<&str>,
    path: &Path,
    bytes: &[u8],
) -> Result<Vec<PathBuf>, FilesError> {
    let (_, missing) = prepare_target(disk, root, walls, path, TargetOp::Create)?;
    write_with_parents(disk, root, walls, path, &missing, false, |target| {
        create_atomic(disk, target, bytes).map_err(|err| rekey_error(path, err))
    })
}
