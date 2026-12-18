use super::check_parents::check_parents;
use super::resolve_target::resolve_target;
use super::target_op::TargetOp;
use crate::disk::Disk;
use crate::FilesError;
use std::path::{Path, PathBuf};

pub(crate) fn resolve_checked(
    disk: &dyn Disk,
    root: &Path,
    walls: Option<&str>,
    path: &Path,
    op: TargetOp,
) -> Result<(PathBuf, Vec<PathBuf>), FilesError> {
    let target = resolve_target(disk, root, walls, path, op == TargetOp::Write)?;
    let missing = check_parents(disk, root, walls, path, &target, op)?;
    Ok((target, missing))
}
