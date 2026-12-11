//! create_link_within: make a symlink at a repository path, inside the root and walls, without clobbering.

use super::create_link::create_link;
use super::prepare_target::prepare_target;
use super::target_op::TargetOp;
use super::write_with_parents;
use crate::FilesError;
use std::path::{Path, PathBuf};

/// Makes a symlink at `path` (relative to `root`, or absolute) whose target text is `text`, and creates its missing
/// parent folders inside the root and walls. The link is made at its own location; its text is written as given and
/// never read through, so a text pointing out of the root or walls is not refused. Anything already at `path`
/// answers Exists, as for create_atomic_within. Off Unix no link is made: the call is Refused.
///
/// Refused, with nothing made, when `path` lies outside the canonical root or the walls, a folder it would make lies
/// outside the walls, a symlink in its parent folders is dangling or leads out of them, or a file is among its
/// parents. A failed call removes only the folders it made; a call that succeeds answers them (absolute, shallowest
/// first). Every error names `path`, except a Disk error on a `root` that cannot be canonicalised.
pub(crate) fn create_link_within(
    root: &Path,
    walls: Option<&str>,
    path: &Path,
    text: &Path,
) -> Result<Vec<PathBuf>, FilesError> {
    let (_, missing) = prepare_target(root, walls, path, TargetOp::Create)?;
    write_with_parents(root, walls, path, &missing, false, |target| {
        create_link(target, text).map_err(|err| match err {
            FilesError::Disk { action, source, .. } => FilesError::Disk { path: path.to_path_buf(), action, source },
            FilesError::Exists { folder, .. } => FilesError::Exists { path: path.to_path_buf(), folder },
            FilesError::Refused { reason, .. } => FilesError::refused(path, reason),
            other => other,
        })
    })
}
