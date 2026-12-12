//! write_atomic_made: write_atomic_within's body, answering the parent folders the write made.

use super::prepare_target::prepare_target;
use super::target_op::TargetOp;
use super::write_atomic::write_atomic;
use super::write_with_parents;
use crate::FilesError;
use std::path::{Path, PathBuf};

/// Writes `path` as write_atomic_within does and answers the folders it made (absolute, shallowest first), so a
/// batch that is rolled back can remove them. A failed call has already removed them and answers only the error.
pub(crate) fn write_atomic_made(
    root: &Path,
    walls: Option<&str>,
    path: &Path,
    bytes: &[u8],
) -> Result<Vec<PathBuf>, FilesError> {
    let (_, missing) = prepare_target(root, walls, path, TargetOp::Write)?;
    write_with_parents(root, walls, path, &missing, true, |target| {
        write_atomic(target, bytes).map_err(|err| match err {
            FilesError::Disk { action, source, .. } => FilesError::Disk { path: path.to_path_buf(), action, source },
            other => other,
        })
    })
}
