//! file_changes: the changes one done-record file made, as a caller's repeat check lists them.

use crate::record::{FileChange, RecordFile, RecordOp};

/// A Move lists its source, then its destination, which holds the source's old bytes.
pub(crate) fn file_changes(file: &RecordFile) -> Vec<FileChange> {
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
