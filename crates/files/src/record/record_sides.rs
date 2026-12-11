//! record_sides: the paths a batch record changed, in record order; a move gives its source then its destination.
//! A path or destination check_batch_path refuses is returned as that refusal, so no caller touches it.
//! A write, create or delete naming a destination is refused as an unreadable record, and so is a link on a write,
//! a link with old content, or a link with empty text.

use super::{check_batch_path, from_hex, BatchRecord, RecordFile, RecordOp, Side};
use crate::FilesError;

pub(crate) fn record_sides(record: &BatchRecord) -> Result<Vec<Side>, FilesError> {
    let mut sides = Vec::with_capacity(record.files.len());
    for file in &record.files {
        // Any destination is checked before the op is, so a bad one is refused by name; only a move may name one.
        std::iter::once(&file.path).chain(&file.destination).try_for_each(|path| check_batch_path(path))?;
        if file.op != RecordOp::Move && file.destination.is_some() {
            return Err(unreadable(file));
        }
        if file.link.as_ref().is_some_and(|text| {
            file.op == RecordOp::Write || file.old_content.is_some() || text.as_os_str().is_empty()
        }) {
            return Err(unreadable(file));
        }
        let link_hashed = file.link.is_some();
        let source = Side {
            path: file.path.clone(),
            old_hash: file.old_hash.clone(),
            new_hash: file.new_hash.clone(),
            old_bytes: old_bytes(file)?,
            link: file.link.clone(),
            link_hashed,
        };
        if file.op != RecordOp::Move {
            sides.push(source);
            continue;
        }
        // The moved bytes or link sit at the destination, which was absent before the move.
        let destination = file.destination.clone().ok_or_else(|| unreadable(file))?;
        sides.push(Side { new_hash: None, ..source });
        sides.push(Side {
            path: destination,
            old_hash: None,
            new_hash: file.old_hash.clone(),
            old_bytes: None,
            link: None,
            link_hashed,
        });
    }
    Ok(sides)
}

fn old_bytes(file: &RecordFile) -> Result<Option<Vec<u8>>, FilesError> {
    file.old_content.as_deref().map(|hex| from_hex(hex).ok_or_else(|| unreadable(file))).transpose()
}

fn unreadable(file: &RecordFile) -> FilesError {
    FilesError::Refused { path: file.path.clone(), reason: "unreadable batch record".to_string() }
}
