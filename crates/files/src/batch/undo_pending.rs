//! undo_pending: undo, or with dry_run plan, every pending batch record in order, keeping whole those that name paths
//! outside the walls, until the first one that stops.

use super::{outside_walls, pending_records, recover_record, relative_error, Kept, RecoveryReport};
use crate::record::BatchRecord;
use crate::walls::Fence;
use crate::FilesError;
use std::path::{Path, PathBuf};

/// The body recover_report, plan_recovery_report and their `_within` forms share; with a fence the records are read
/// from `.xiu/batches` held to the root (batches_folder) and every file a record names is held to the root and walls.
/// Under a fence, a record naming a path outside the walls is kept whole (nothing restored, swept or deleted, its
/// record file stays), listed in `kept`, and recovery goes on to the next record. Recovery stops at the first Refused
/// or Disk error; records before it are already recovered (or planned). A record that fails to parse, or is a symlink
/// under a fence, stops recovery before anything is undone, because pending_records reads every record first; off
/// Unix every record holding a link that is not kept is planned first (check_links), and its first refusal stops
/// recovery the same way. The stop names its path relative to `root`.
pub(crate) fn undo_pending(root: &Path, fence: Option<Fence<'_>>, dry_run: bool) -> RecoveryReport {
    let records = match pending_records(root, fence) {
        Ok(records) => records,
        Err(error) => {
            return RecoveryReport { recovered: Vec::new(), kept: Vec::new(), stopped: Some(relative_error(root, error)) }
        }
    };
    let mut report = RecoveryReport { recovered: Vec::new(), kept: Vec::new(), stopped: None };
    if let Err(error) = check_links(root, fence, &records) {
        report.stopped = Some(relative_error(root, error));
        return report;
    }
    for (path, record) in &records {
        if let Some(fence) = fence {
            let outside = outside_walls(fence.walls, record);
            if !outside.is_empty() {
                report.kept.push(Kept { batch_id: record.batch_id.clone(), paths: outside });
                continue;
            }
        }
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

/// Off Unix a link cannot be made again, so every record recovery would undo that holds a link is first planned (a
/// dry run, which refuses a link restore before any step): the first refusal stops recovery before any record is
/// touched, rather than after the records before it were undone. On Unix nothing is checked here.
fn check_links(
    root: &Path,
    fence: Option<Fence<'_>>,
    records: &[(PathBuf, BatchRecord)],
) -> Result<(), FilesError> {
    if cfg!(unix) {
        return Ok(());
    }
    let kept = |record: &BatchRecord| fence.is_some_and(|fence| !outside_walls(fence.walls, record).is_empty());
    records
        .iter()
        .filter(|(_, record)| !kept(record) && record.files.iter().any(|file| file.link.is_some()))
        .try_for_each(|(path, record)| recover_record(root, fence, path, record, true).map(drop))
}
