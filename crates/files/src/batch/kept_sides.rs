//! kept_sides: every side a batch record names, as a Kept lists them.

use super::{KeptOp, KeptSide};
use crate::record::{BatchRecord, RecordOp};

/// One side per write and delete and two per move (source, then destination), in record order; each side's `link`
/// is whether its record file names a link. A move with no destination gives only its source: record_sides refuses
/// such a record before recovery keeps it.
pub(crate) fn kept_sides(record: &BatchRecord) -> Vec<KeptSide> {
    record
        .files
        .iter()
        .flat_map(|file| {
            let link = file.link.is_some();
            let side = |path: &std::path::Path, op| KeptSide { path: path.to_path_buf(), link, op };
            match file.op {
                RecordOp::Write => vec![side(&file.path, KeptOp::Write)],
                RecordOp::Delete => vec![side(&file.path, KeptOp::Delete)],
                RecordOp::Move => std::iter::once(side(&file.path, KeptOp::MoveSource))
                    .chain(file.destination.as_deref().map(|to| side(to, KeptOp::MoveDestination)))
                    .collect(),
            }
        })
        .collect()
}
