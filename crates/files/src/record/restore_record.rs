//! restore_record: put every file a batch record changed back as it was, or with dry_run say what that would do.

use super::{current_hash, record_sides, restore_side, side_hash, undo_steps, BatchRecord, FileChange, RecordOp};
use crate::walls::Fence;
use crate::write::resolve_target::resolve_target;
use crate::FilesError;
use std::path::Path;

/// Every side is checked before any is touched, so a Stale or Refused leaves the disk as it was. With a fence every
/// side is first resolved against the root and walls: a side with old bytes is written through a symlink, so its
/// target is checked; the others are deleted or made a link as they stand, so only their own location is. Then, with
/// a fence, every file side's read target is resolved and checked before it is hashed, so a link to outside the root
/// or walls or a dangling link is Refused before anything is touched; deleting a side still removes the link itself.
/// A link side is hashed from its own target text and never followed. Without a fence each side is read at its path
/// as written. A side that puts back a link is reported as a Write.
pub(crate) fn restore_record(
    root: &Path,
    fence: Option<Fence<'_>>,
    record: &BatchRecord,
    dry_run: bool,
) -> Result<Vec<FileChange>, FilesError> {
    let sides = record_sides(record)?;
    if let Some(Fence { walls }) = fence {
        for side in &sides {
            resolve_target(root, walls, &side.path, side.old_bytes.is_some())?;
        }
    }
    let steps = undo_steps(sides, |side| match fence {
        Some(Fence { walls }) if !side.link_hashed => current_hash(&resolve_target(root, walls, &side.path, true)?),
        _ => side_hash(root, side),
    })?;
    // Refused before any step is written, so off Unix an undo that would need a link leaves the disk as it was.
    if let Some(side) = steps.iter().find(|side| cfg!(not(unix)) && side.link.is_some()) {
        return Err(FilesError::Refused {
            path: side.path.clone(),
            reason: "cannot restore a link on this platform".to_string(),
        });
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
