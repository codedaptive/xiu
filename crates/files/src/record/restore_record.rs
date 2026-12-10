//! restore_record: put every file a batch record changed back as it was, or with dry_run say what that would do.

use super::{current_hash, record_sides, restore_side, undo_steps, BatchRecord, FileChange, RecordOp};
use crate::FilesError;
use std::path::Path;

/// Every side is checked before any is touched, so a Stale leaves the disk as it was.
pub(crate) fn restore_record(root: &Path, record: &BatchRecord, dry_run: bool) -> Result<Vec<FileChange>, FilesError> {
    let steps = undo_steps(record_sides(record)?, |path| current_hash(&root.join(path)))?;
    if !dry_run {
        for side in &steps {
            restore_side(root, side)?;
        }
    }
    Ok(steps
        .into_iter()
        .map(|side| FileChange {
            op: if side.old_bytes.is_some() { RecordOp::Write } else { RecordOp::Delete },
            path: side.path,
            destination: None,
            old_hash: side.new_hash,
            new_hash: side.old_hash,
        })
        .collect())
}
