use super::{record_sides, restore_side, side_hash, undo_steps, BatchRecord, FileChange, RecordOp};
use crate::disk::Disk;
use crate::walls::Fence;
use crate::write::link_unsupported::link_unsupported;
use crate::write::resolve_checked::resolve_checked;
use crate::{FilesError, TargetOp};
use std::path::Path;

pub(crate) fn restore_record(
    disk: &dyn Disk,
    root: &Path,
    fence: Fence<'_>,
    record: &BatchRecord,
    dry_run: bool,
) -> Result<Vec<FileChange>, FilesError> {
    let sides = record_sides(record)?;
    for side in &sides {
        let op = match (&side.old_bytes, &side.link) {
            (Some(_), _) => TargetOp::Write,
            (None, Some(_)) => TargetOp::Create,
            (None, None) => TargetOp::Delete,
        };
        resolve_checked(disk, root, fence.walls, &side.path, op)?;
    }
    let steps = undo_steps(sides, |side| side_hash(disk, root, fence, side))?;
    if let Some(side) = steps.iter().find(|side| cfg!(not(unix)) && side.link.is_some()) {
        return Err(link_unsupported(&side.path));
    }
    if !dry_run {
        for side in &steps {
            restore_side(disk, root, fence, side)?;
        }
    }
    Ok(steps
        .into_iter()
        .map(|side| FileChange {
            op: if side.old_bytes.is_some() || side.link.is_some() { RecordOp::Write } else { RecordOp::Delete },
            path: side.path,
            destination: None,
            old_hash: side.new_hash,
            new_hash: side.old_hash,
        })
        .collect())
}
