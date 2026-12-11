//! done_changes: the file changes a finished batch made, read from its done record, for a caller's repeat check.

use super::{finished_record, relative_error};
use crate::record::{FileChange, RecordFile, RecordOp};
use crate::{hash_bytes, FilesError};
use std::path::Path;

/// Ok(None) when the batch has no done record or a file it changed no longer holds what the batch left. The changes
/// are listed in record order, a Move as two entries (see file_changes). An error names its path relative to `root`.
pub fn done_changes(root: &Path, canonical: &[u8]) -> Result<Option<Vec<FileChange>>, FilesError> {
    let record = finished_record(root, None, &hash_bytes(canonical)).map_err(|error| relative_error(root, error))?;
    Ok(record.map(|record| record.files.iter().flat_map(file_changes).collect()))
}

/// A Move lists its source, then its destination, which holds the source's old bytes.
fn file_changes(file: &RecordFile) -> Vec<FileChange> {
    let change =
        |path, destination, old_hash, new_hash| FileChange { op: file.op, path, destination, old_hash, new_hash };
    match (file.op, &file.destination) {
        (RecordOp::Move, Some(destination)) => vec![
            change(file.path.clone(), Some(destination.clone()), file.old_hash.clone(), None),
            change(destination.clone(), None, None, file.old_hash.clone()),
        ],
        (RecordOp::Delete, _) => vec![change(file.path.clone(), None, file.old_hash.clone(), None)],
        _ => vec![change(file.path.clone(), None, file.old_hash.clone(), file.new_hash.clone())],
    }
}
