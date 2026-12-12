//! restore_record: put every file a batch record changed back as it was, or with dry_run say what that would do.

use super::{record_sides, restore_side, side_hash, undo_steps, BatchRecord, FileChange, RecordOp};
use crate::walls::Fence;
use crate::write::link_unsupported::link_unsupported;
use crate::write::check_parents::check_parents;
use crate::write::resolve_target::resolve_target;
use crate::{FilesError, TargetOp};
use std::path::Path;

pub(crate) fn restore_record(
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
        let target = resolve_target(root, fence.walls, &side.path, op == TargetOp::Write)?;
        check_parents(root, fence.walls, &side.path, &target, op)?;
    }
    let steps = undo_steps(sides, |side| side_hash(root, fence, side))?;
    if let Some(side) = steps.iter().find(|side| cfg!(not(unix)) && side.link.is_some()) {
        return Err(link_unsupported(&side.path));
    }
    if !dry_run {
        for side in &steps {
            restore_side(root, fence, side)?;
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
