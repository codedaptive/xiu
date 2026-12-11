//! plan_recovery: what recover would undo, checked against the disk, with nothing written or deleted.

use super::{plan_recovery_report, Recovered};
use crate::FilesError;
use std::path::Path;

/// Deprecated: use plan_recovery_within, which holds every path to the root and walls and keeps the records planned
/// before the stop; removed once edits, cli and refactor have moved. An error names its path relative to `root`.
pub fn plan_recovery(root: &Path) -> Result<Vec<Recovered>, FilesError> {
    let report = plan_recovery_report(root);
    report.stopped.map_or(Ok(report.recovered), Err)
}
