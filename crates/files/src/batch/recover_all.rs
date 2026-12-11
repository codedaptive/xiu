//! recover_all: the body recover, plan_recovery and their `_within` forms share; undo every batch left pending, or
//! with dry_run say what that would do.

use super::{pending_records, recover_record, Recovered};
use crate::walls::Fence;
use crate::FilesError;
use std::path::Path;

/// Stops at the first record it must refuse; without dry_run, records before it are already recovered.
pub(crate) fn recover_all(root: &Path, fence: Option<Fence<'_>>, dry_run: bool) -> Result<Vec<Recovered>, FilesError> {
    pending_records(root)?.iter().map(|(path, record)| recover_record(root, fence, path, record, dry_run)).collect()
}
