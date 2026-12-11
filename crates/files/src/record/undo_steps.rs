//! undo_steps: which sides of a record still need putting back, after checking every one against the disk.

use super::Side;
use crate::FilesError;

/// `observe` gives a side's hash now (None: absent). A side at its old hash is already restored and dropped, even
/// when its old and new hash are equal (a write that left the file unchanged), so a repeat restores nothing; one at
/// its new hash needs restoring; any other hash is Stale before anything is touched.
/// Sides to write back (bytes or a link) come before sides to delete, so a move's source is back before its
/// destination goes.
pub(crate) fn undo_steps(
    sides: Vec<Side>,
    mut observe: impl FnMut(&Side) -> Result<Option<String>, FilesError>,
) -> Result<Vec<Side>, FilesError> {
    let mut steps = Vec::with_capacity(sides.len());
    for side in sides {
        let found = observe(&side)?;
        if found == side.old_hash {
            continue;
        }
        if found != side.new_hash {
            return Err(FilesError::Stale { path: side.path, expected: side.new_hash, found });
        }
        steps.push(side);
    }
    let (mut writes, deletes): (Vec<Side>, Vec<Side>) =
        steps.into_iter().partition(|side| side.old_bytes.is_some() || side.link.is_some());
    writes.extend(deletes);
    Ok(writes)
}
