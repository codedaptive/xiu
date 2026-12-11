//! recover: undo every batch a killed run left pending, so the repository is back as it was before each.

use super::{recover_all, relative_error, Recovered};
use crate::FilesError;
use std::path::Path;

/// Stops at the first record it must refuse; records before it are already recovered. An error names its path
/// relative to `root`.
/// Deprecated: use recover_within; removed once edits, cli and refactor have moved.
pub fn recover(root: &Path) -> Result<Vec<Recovered>, FilesError> {
    recover_all(root, None, false).map_err(|error| relative_error(root, error))
}
