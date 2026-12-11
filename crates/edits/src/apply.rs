use crate::{apply_within, Applied, PlannedWrite, TingClient};
use files::FilesError;
use std::path::Path;

/// `apply_within` with no zone walls: the write is held to the repository root, and a symlink at `target` is
/// resolved and written through (a create plan answers `FilesError::Exists` for a live link; a dangling one is
/// refused).
pub fn apply(repo: &Path, target: &Path, plan: &PlannedWrite, ting: &dyn TingClient) -> Result<Applied, FilesError> {
    apply_within(repo, None, target, plan, ting)
}
