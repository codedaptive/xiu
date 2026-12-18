use super::{kept_sides, outside_walls, pending_records, recover_record, relative_error, resolve_sides, Kept, RecoveryReport};
use crate::disk::Disk;
use crate::record::{record_sides, BatchRecord};
use crate::walls::Fence;
use crate::FilesError;
use std::path::{Path, PathBuf};

pub(crate) fn undo_pending(disk: &dyn Disk, root: &Path, fence: Fence<'_>, dry_run: bool) -> RecoveryReport {
    let records = match pending_records(disk, root) {
        Ok(records) => records,
        Err(error) => {
            return RecoveryReport::new(Vec::new(), Vec::new(), Some(relative_error(root, error)))
        }
    };
    let decided: Vec<(&PathBuf, &BatchRecord, Option<Kept>)> =
        records.iter().map(|(path, record)| (path, record, kept(disk, root, fence, record))).collect();
    let mut report =
        RecoveryReport::new(Vec::new(), decided.iter().filter_map(|(_, _, kept)| kept.clone()).collect(), None);
    let undone: Vec<(&PathBuf, &BatchRecord)> =
        decided.iter().filter(|(_, _, kept)| kept.is_none()).map(|(path, record, _)| (*path, *record)).collect();
    if let Err(error) = check_links(disk, root, fence, &undone) {
        report.stopped = Some(relative_error(root, error));
        return report;
    }
    for (path, record) in undone {
        match recover_record(disk, root, fence, path, record, dry_run) {
            Ok(recovered) => report.recovered.push(recovered),
            Err(error) => {
                report.stopped = Some(relative_error(root, error));
                break;
            }
        }
    }
    report
}

fn kept(disk: &dyn Disk, root: &Path, fence: Fence<'_>, record: &BatchRecord) -> Option<Kept> {
    let outside = outside_walls(fence.walls, record);
    if outside.is_empty() {
        return None;
    }
    let sides = record_sides(record).ok()?;
    resolve_sides(disk, root, None, &sides)
        .is_ok()
        .then(|| Kept::with_sides(record.batch_id.clone(), outside, kept_sides(record)))
}

fn check_links(
    disk: &dyn Disk,
    root: &Path,
    fence: Fence<'_>,
    records: &[(&PathBuf, &BatchRecord)],
) -> Result<(), FilesError> {
    if cfg!(unix) {
        return Ok(());
    }
    records
        .iter()
        .filter(|(_, record)| record.files.iter().any(|file| file.link.is_some()))
        .try_for_each(|(path, record)| recover_record(disk, root, fence, path, record, true).map(drop))
}
