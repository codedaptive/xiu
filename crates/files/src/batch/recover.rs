//! recover: undo every batch a killed run left pending, so the repository is back as it was before each.

use super::{recover_report, Recovered};
use crate::FilesError;
use std::path::Path;

/// Deprecated: use recover_within, which holds every path to the root and walls and keeps the records undone before
/// the stop; removed once edits, cli and refactor have moved. Stops at the first record it must refuse; records
/// before it are already recovered. An error names its path relative to `root`.
pub fn recover(root: &Path) -> Result<Vec<Recovered>, FilesError> {
    let report = recover_report(root);
    report.stopped.map_or(Ok(report.recovered), Err)
}
