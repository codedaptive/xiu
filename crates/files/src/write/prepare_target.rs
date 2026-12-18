use super::found_at::found_at;
use super::resolve_checked::resolve_checked;
use super::target_op::TargetOp;
use crate::FilesError;
use std::io;
use std::path::{Path, PathBuf};

pub(crate) fn prepare_target(
    root: &Path,
    walls: Option<&str>,
    path: &Path,
    op: TargetOp,
) -> Result<(PathBuf, Vec<PathBuf>), FilesError> {
    let (target, missing) = resolve_checked(root, walls, path, op)?;
    match (op, found_at(&target)) {
        (TargetOp::Create, Ok(Some(folder))) => Err(FilesError::Exists { path: path.to_path_buf(), folder }),
        (_, Ok(Some(true))) => Err(FilesError::refused(path, "is a folder")),
        (TargetOp::Delete, Ok(None)) => Err(FilesError::Missing { path: path.to_path_buf() }),
        (_, Ok(_)) => Ok((target, missing)),
        (_, Err(source)) => Err(disk(path, source)),
    }
}

fn disk(path: &Path, source: io::Error) -> FilesError {
    FilesError::Disk { path: path.to_path_buf(), action: "resolve", source }
}
