//! done_changes_within: the file changes a finished batch made, read from its done record held to the root and the
//! walls, for a caller's repeat check.

use super::{file_changes, read_held_record, relative_error};
use crate::record::{record_path, record_sides, side_hash, BatchRecord, BatchState, FileChange};
use crate::walls::Fence;
use crate::write::resolve_target::resolve_target;
use crate::FilesError;
use std::path::Path;

pub fn done_changes_within(
    root: &Path,
    walls: Option<&str>,
    batch_id: &str,
) -> Result<Option<Vec<FileChange>>, FilesError> {
    let record = done_record_within(root, Fence { walls }, batch_id).map_err(|error| relative_error(root, error))?;
    Ok(record.map(|record| record.files.iter().flat_map(file_changes).collect()))
}

fn done_record_within(root: &Path, fence: Fence<'_>, batch_id: &str) -> Result<Option<BatchRecord>, FilesError> {
    let Some(record) = read_held_record(root, &record_path(root, batch_id)?)? else {
        return Ok(None);
    };
    if record.state != BatchState::Done {
        return Ok(None);
    }
    let sides = record_sides(&record)?;
    for side in &sides {
        resolve_target(root, fence.walls, &side.path, !side.link_hashed)?;
    }
    for side in &sides {
        if side_hash(root, fence, side)? != side.new_hash {
            return Ok(None);
        }
    }
    Ok(Some(record))
}
