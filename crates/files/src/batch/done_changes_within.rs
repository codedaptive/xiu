//! done_changes_within: the file changes a finished batch made, read from its done record held to the root and the
//! walls, for a caller's repeat check.

use super::{file_changes, read_held_record, relative_error};
use crate::record::{record_path, record_sides, side_hash, BatchRecord, BatchState, FileChange};
use crate::walls::Fence;
use crate::write::read_location::read_location;
use crate::FilesError;
use std::path::Path;

/// The same shape as done_changes: Ok(None) when the batch has no done record or a file it changed no longer holds
/// what the batch left; otherwise the changes in record order, a Move as two entries (see file_changes). The record
/// is read from `.xiu/batches` held to the root. Every path it names is resolved against the root, then `walls`,
/// before any side is read or hashed, so a path outside them, or one through a dangling or outward link, is Refused
/// even when an earlier file would already have answered None. An error names its path relative to `root`.
pub fn done_changes_within(
    root: &Path,
    walls: Option<&str>,
    batch_id: &str,
) -> Result<Option<Vec<FileChange>>, FilesError> {
    let record = done_record_within(root, Fence { walls }, batch_id).map_err(|error| relative_error(root, error))?;
    Ok(record.map(|record| record.files.iter().flat_map(file_changes).collect()))
}

/// The done record when every side still holds its new hash. All sides are resolved first, as side_hash resolves
/// them (a file side followed, a link-hashed side at its own location); only then is any side hashed.
fn done_record_within(root: &Path, fence: Fence<'_>, batch_id: &str) -> Result<Option<BatchRecord>, FilesError> {
    let Some(record) = read_held_record(root, Some(fence), &record_path(root, batch_id)?)? else {
        return Ok(None);
    };
    if record.state != BatchState::Done {
        return Ok(None);
    }
    let sides = record_sides(&record)?;
    for side in &sides {
        read_location(root, Some(fence), &side.path, !side.link_hashed)?;
    }
    for side in &sides {
        if side_hash(root, Some(fence), side)? != side.new_hash {
            return Ok(None);
        }
    }
    Ok(Some(record))
}
