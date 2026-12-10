//! recover: undo every batch a killed run left pending, so the repository is back as it was before each.

use super::{pending_records, recover_record, relative_error, Recovered};
use crate::FilesError;
use std::path::Path;

/// Stops at the first record it must refuse; records before it are already recovered. An error names its path
/// relative to `root`.
pub fn recover(root: &Path) -> Result<Vec<Recovered>, FilesError> {
    pending_records(root)
        .and_then(|records| records.iter().map(|(path, record)| recover_record(root, path, record, false)).collect())
        .map_err(|error| relative_error(root, error))
}
