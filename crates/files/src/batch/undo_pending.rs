//! undo_pending: undo, or with dry_run plan, every pending batch record in order, until the first one that stops.
//! Under walls a record is kept whole only when it names a path outside the walls and every path it names resolves
//! inside the root; a record with a path outside the root, or an unreadable one, is Refused.

use super::{outside_walls, pending_records, recover_record, relative_error, Kept, RecoveryReport};
use crate::record::{record_sides, BatchRecord};
use crate::walls::Fence;
use crate::write::resolve_target::resolve_target;
use crate::FilesError;
use std::path::{Path, PathBuf};

/// The body recover_report, plan_recovery_report and their `_within` forms share; with a fence the records are read
/// from `.xiu/batches` held to the root (batches_folder) and every file a record names is held to the root and walls.
/// Under a fence, a record naming a path outside the walls whose every side resolves inside the root is kept whole
/// (nothing restored, swept or deleted, its record file stays) and listed in `kept`, in file-name order; recovery goes
/// on to the next record. A record with a side outside the root is not kept: recovery refuses it. Recovery stops at
/// the first Refused or Disk error; records before it are already recovered (or planned). A record that fails to
/// parse, or is a symlink under a fence, stops recovery before anything is undone, because pending_records reads
/// every record first; off Unix every record holding a link that is not kept is planned first (check_links), and its
/// first refusal stops recovery the same way, with `kept` already filled. The stop names its path relative to `root`.
pub(crate) fn undo_pending(root: &Path, fence: Option<Fence<'_>>, dry_run: bool) -> RecoveryReport {
    let records = match pending_records(root, fence) {
        Ok(records) => records,
        Err(error) => {
            return RecoveryReport { recovered: Vec::new(), kept: Vec::new(), stopped: Some(relative_error(root, error)) }
        }
    };
    let decided: Vec<(&PathBuf, &BatchRecord, Option<Kept>)> =
        records.iter().map(|(path, record)| (path, record, kept(root, fence, record))).collect();
    let mut report = RecoveryReport {
        recovered: Vec::new(),
        kept: decided.iter().filter_map(|(_, _, kept)| kept.clone()).collect(),
        stopped: None,
    };
    let undone: Vec<(&PathBuf, &BatchRecord)> =
        decided.iter().filter(|(_, _, kept)| kept.is_none()).map(|(path, record, _)| (*path, *record)).collect();
    if let Err(error) = check_links(root, fence, &undone) {
        report.stopped = Some(relative_error(root, error));
        return report;
    }
    for (path, record) in undone {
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

/// Root first, then walls: under a fence a record is kept only when it names a path outside the walls and every side
/// resolves inside the root with no walls, followed as side_hash follows it (a link-hashed side at its own location).
fn kept(root: &Path, fence: Option<Fence<'_>>, record: &BatchRecord) -> Option<Kept> {
    let outside = outside_walls(fence?.walls, record);
    if outside.is_empty() {
        return None;
    }
    let sides = record_sides(record).ok()?;
    sides
        .iter()
        .all(|side| resolve_target(root, None, &side.path, !side.link_hashed).is_ok())
        .then(|| Kept { batch_id: record.batch_id.clone(), paths: outside })
}

/// Off Unix a link cannot be made again, so every record recovery would undo that holds a link is first planned (a
/// dry run, which refuses a link restore before any step): the first refusal stops recovery before any record is
/// touched, rather than after the records before it were undone. On Unix nothing is checked here.
fn check_links(
    root: &Path,
    fence: Option<Fence<'_>>,
    records: &[(&PathBuf, &BatchRecord)],
) -> Result<(), FilesError> {
    if cfg!(unix) {
        return Ok(());
    }
    records
        .iter()
        .filter(|(_, record)| record.files.iter().any(|file| file.link.is_some()))
        .try_for_each(|(path, record)| recover_record(root, fence, path, record, true).map(drop))
}
