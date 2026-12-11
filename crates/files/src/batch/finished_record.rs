//! finished_record: a batch's done record, while every path it changed still holds what the batch left there.

use crate::record::{current_hash, read_record, record_path, record_sides, BatchRecord, BatchState};
use crate::FilesError;
use std::path::Path;

/// None when the batch has no record, its record is not done, or a path it changed holds something else now.
pub(crate) fn finished_record(root: &Path, batch_id: &str) -> Result<Option<BatchRecord>, FilesError> {
    let Some(record) = read_record(&record_path(root, batch_id)?)? else {
        return Ok(None);
    };
    if record.state != BatchState::Done {
        return Ok(None);
    }
    for side in record_sides(&record)? {
        if current_hash(&root.join(&side.path))? != side.new_hash {
            return Ok(None);
        }
    }
    Ok(Some(record))
}
