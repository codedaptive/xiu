use super::found_at::found_at;
use super::resolve_checked::resolve_checked;
use super::target_op::TargetOp;
use crate::disk::Disk;
use crate::FilesError;
use std::io;
use std::path::{Path, PathBuf};

pub(crate) fn prepare_target(
    disk: &dyn Disk,
    root: &Path,
    walls: Option<&str>,
    path: &Path,
    op: TargetOp,
) -> Result<(PathBuf, Vec<PathBuf>), FilesError> {
    let (target, missing) = resolve_checked(disk, root, walls, path, op)?;
    let found = found_at(disk, &target).map_err(|source| disk_error(path, source))?;
    match (op, found) {
        (TargetOp::Create, Some(folder)) => Err(FilesError::Exists { path: path.to_path_buf(), folder }),
        (TargetOp::Delete, None) => Err(FilesError::Missing { path: path.to_path_buf() }),
        _ => FilesError::refuse_folder(path, found),
    }?;
    Ok((target, missing))
}

fn disk_error(path: &Path, source: io::Error) -> FilesError {
    FilesError::Disk { path: path.to_path_buf(), action: "resolve", source }
}
