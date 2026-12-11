//! undo_pending: undo, or with dry_run plan, every pending batch record in order until the first one that stops.

use super::{pending_records, recover_record, relative_error, RecoveryReport};
use crate::walls::Fence;
use std::path::Path;

/// The body recover_report, plan_recovery_report and their `_within` forms share; with a fence the records are read
/// from `.xiu/batches` held to the root (batches_folder) and every file a record names is held to the root and walls.
/// Recovery stops at the first stop; records before it are already recovered (or planned). A record that fails to
/// parse, or is a symlink under a fence, stops recovery before anything is undone, because pending_records reads every
/// record first. The stop names its path relative to `root`.
pub(crate) fn undo_pending(root: &Path, fence: Option<Fence<'_>>, dry_run: bool) -> RecoveryReport {
    let records = match pending_records(root, fence) {
        Ok(records) => records,
        Err(error) => return RecoveryReport { recovered: Vec::new(), stopped: Some(relative_error(root, error)) },
    };
    let mut report = RecoveryReport { recovered: Vec::new(), stopped: None };
    for (path, record) in &records {
        match recover_record(root, fence, path, record, dry_run) {
            Ok(recovered) => report.recovered.push(recovered),
            Err(error) => {
                report.stopped = Some(relative_error(root, error));
                break;
            }
        }
    }
    report
}
