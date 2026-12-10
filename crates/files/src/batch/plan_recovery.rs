//! plan_recovery: what recover would undo, checked against the disk, with nothing written or deleted.

use super::{pending_records, recover_record, relative_error, Recovered};
use crate::FilesError;
use std::path::Path;

/// An error names its path relative to `root`.
pub fn plan_recovery(root: &Path) -> Result<Vec<Recovered>, FilesError> {
    pending_records(root)
        .and_then(|records| records.iter().map(|(path, record)| recover_record(root, path, record, true)).collect())
        .map_err(|error| relative_error(root, error))
}
