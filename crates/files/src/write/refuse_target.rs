use super::target_op::TargetOp;
use crate::FilesError;
use std::path::Path;

pub(crate) fn refuse_target(path: &Path, op: TargetOp, found: Option<bool>) -> Result<(), FilesError> {
    match (op, found) {
        (TargetOp::Create, Some(folder)) => Err(FilesError::Exists { path: path.to_path_buf(), folder }),
        (TargetOp::Delete, None) => Err(FilesError::Missing { path: path.to_path_buf() }),
        _ => FilesError::refuse_folder(path, found),
    }
}
