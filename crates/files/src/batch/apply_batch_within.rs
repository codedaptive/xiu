//! apply_batch_within: make every item's change or none, inside the root and walls, behind a pending record that
//! recovery can undo after a kill.

use super::{apply_fenced, relative_error, BatchItem, BatchOutcome};
use crate::walls::Fence;
use crate::FilesError;
use std::path::Path;

/// As apply_batch, but every path is resolved through its symlinks (a Move destination at its own location) and held
/// to the canonical root and the walls, and `.xiu/batches` to the root, before any record or file is read: one refused
/// item refuses the batch, with nothing written and no record made. A folder a Write or Move would make above the
/// walls is refused later, when its item is reached: the record is written, that item makes no folder, the files
/// written before it are put back, and the record is removed. A symlink is written through to its target, and a
/// Move source or Delete removes a link itself, and a Move of a link makes a link at its destination. `walls` is the
/// CODETEAM_ZONE_WALLS value from the caller. An error names its path relative to `root`.
pub fn apply_batch_within(
    root: &Path,
    walls: Option<&str>,
    canonical: &[u8],
    items: &[BatchItem],
) -> Result<BatchOutcome, FilesError> {
    apply_fenced(root, Some(Fence { walls }), canonical, items).map_err(|error| relative_error(root, error))
}
