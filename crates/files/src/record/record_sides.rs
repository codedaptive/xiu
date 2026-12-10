//! record_sides: the paths a batch record changed, in record order; a move gives its source then its destination.

use super::{from_hex, BatchRecord, RecordFile, RecordOp, Side};
use crate::FilesError;

pub(crate) fn record_sides(record: &BatchRecord) -> Result<Vec<Side>, FilesError> {
    let mut sides = Vec::with_capacity(record.files.len());
    for file in &record.files {
        let source = Side {
            path: file.path.clone(),
            old_hash: file.old_hash.clone(),
            new_hash: file.new_hash.clone(),
            old_bytes: old_bytes(file)?,
        };
        if file.op != RecordOp::Move {
            sides.push(source);
            continue;
        }
        // The moved bytes sit at the destination, which was absent before the move.
        let destination = file.destination.clone().ok_or_else(|| unreadable(file))?;
        sides.push(Side { new_hash: None, ..source });
        sides.push(Side { path: destination, old_hash: None, new_hash: file.old_hash.clone(), old_bytes: None });
    }
    Ok(sides)
}

fn old_bytes(file: &RecordFile) -> Result<Option<Vec<u8>>, FilesError> {
    file.old_content.as_deref().map(|hex| from_hex(hex).ok_or_else(|| unreadable(file))).transpose()
}

fn unreadable(file: &RecordFile) -> FilesError {
    FilesError::Refused { path: file.path.clone(), reason: "unreadable batch record".to_string() }
}
