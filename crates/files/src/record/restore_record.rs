//! restore_record: put every file a batch record changed back as it was, or with dry_run say what that would do.

use super::{record_sides, restore_side, side_hash, undo_steps, BatchRecord, FileChange, RecordOp};
use crate::walls::Fence;
use crate::write::link_unsupported::link_unsupported;
use crate::write::check_parents::check_parents;
use crate::write::resolve_target::resolve_target;
use crate::{FilesError, TargetOp};
use std::path::Path;

/// Every side is checked before any is touched, so a Stale or Refused leaves the disk as it was. With a fence every
/// side is first resolved against the root and walls: a side with old bytes is written through a symlink, so its
/// target is checked; the others are deleted or made a link as they stand, so only their own location is. Each
/// resolved side's parents are checked next, as the form that restores it checks them: a parent that is a file is
/// Refused, and for a side with old bytes or a link a folder it would make above the walls is Refused. Then every
/// side is observed through side_hash with the fence: under a fence a file side due to be deleted is observed through
/// its link, so a link inside the root and walls is removed when its bytes match, and an outside or dangling one is
/// Refused before anything is touched. A link side is hashed from its own target text and never followed, and a
/// regular file in its place matches neither of its hashes, so it is Stale. A side that puts back a link is reported
/// as a Write.
pub(crate) fn restore_record(
    root: &Path,
    fence: Option<Fence<'_>>,
    record: &BatchRecord,
    dry_run: bool,
) -> Result<Vec<FileChange>, FilesError> {
    let sides = record_sides(record)?;
    if let Some(Fence { walls }) = fence {
        for side in &sides {
            let op = match (&side.old_bytes, &side.link) {
                (Some(_), _) => TargetOp::Write,
                (None, Some(_)) => TargetOp::Create,
                (None, None) => TargetOp::Delete,
            };
            let target = resolve_target(root, walls, &side.path, op == TargetOp::Write)?;
            check_parents(root, walls, &side.path, &target, op)?;
        }
    }
    let steps = undo_steps(sides, |side| side_hash(root, fence, side))?;
    // Refused before any step is written, so off Unix an undo that would need a link leaves the disk as it was.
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
