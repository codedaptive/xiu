//! plan_recovery: what recover would undo, checked against the disk, with nothing written or deleted.

use super::{pending_records, recover_record, Recovered};
use crate::FilesError;
use std::path::Path;

pub fn plan_recovery(root: &Path) -> Result<Vec<Recovered>, FilesError> {
    pending_records(root)?.iter().map(|(path, record)| recover_record(root, path, record, true)).collect()
}
