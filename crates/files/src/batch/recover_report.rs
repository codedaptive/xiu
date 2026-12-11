//! recover_report: undo every batch a killed run left pending, and report the records undone and what stopped it.

use super::{undo_pending, RecoveryReport};
use std::path::Path;

/// Stops at the first record it cannot recover; the records undone before it stay undone and are listed.
pub fn recover_report(root: &Path) -> RecoveryReport {
    undo_pending(root, None, false)
}
