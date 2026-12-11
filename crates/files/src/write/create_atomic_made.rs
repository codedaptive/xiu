//! create_atomic_made: the body of create_atomic_within, answering the parent folders the create made.

use super::create_atomic::create_atomic;
use super::prepare_target::prepare_target;
use super::target_op::TargetOp;
use super::write_with_parents;
use crate::FilesError;
use std::path::{Path, PathBuf};

/// Creates `path` as create_atomic_within does and answers the folders it made (absolute, shallowest first), so a
/// batch that is rolled back can remove them. A failed call has already removed them and answers only the error.
pub(crate) fn create_atomic_made(
    root: &Path,
    walls: Option<&str>,
    path: &Path,
    bytes: &[u8],
) -> Result<Vec<PathBuf>, FilesError> {
    let (_, missing) = prepare_target(root, walls, path, TargetOp::Create)?;
    write_with_parents(root, walls, path, &missing, false, |target| {
        create_atomic(target, bytes).map_err(|err| match err {
            FilesError::Disk { action, source, .. } => FilesError::Disk { path: path.to_path_buf(), action, source },
            FilesError::Exists { folder, .. } => FilesError::Exists { path: path.to_path_buf(), folder },
            other => other,
        })
    })
}
