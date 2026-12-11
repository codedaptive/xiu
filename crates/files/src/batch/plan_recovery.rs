//! plan_recovery: what recover would undo, checked against the disk, with nothing written or deleted.

use super::{recover_all, relative_error, Recovered};
use crate::FilesError;
use std::path::Path;

/// An error names its path relative to `root`.
/// Deprecated: use plan_recovery_within; removed once edits, cli and refactor have moved.
pub fn plan_recovery(root: &Path) -> Result<Vec<Recovered>, FilesError> {
    recover_all(root, None, true).map_err(|error| relative_error(root, error))
}
