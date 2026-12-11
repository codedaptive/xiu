//! plan_recovery_report: what recover_report would undo and where it would stop, with nothing written or deleted.

use super::{undo_pending, RecoveryReport};
use std::path::Path;

pub fn plan_recovery_report(root: &Path) -> RecoveryReport {
    undo_pending(root, None, true)
}
