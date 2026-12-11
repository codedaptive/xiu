//! apply_batch: make every item's change or none, behind a pending record that recovery can undo after a kill.

use super::{apply_fenced, relative_error, BatchItem, BatchOutcome};
use crate::FilesError;
use std::path::Path;

/// The record is written `pending` before any file and rewritten `done` after the last, where it stays as the
/// receipt undo reads. Paths are joined to `root` and written as given. An error names its path relative to `root`.
/// Deprecated: use apply_batch_within; removed once edits, cli and refactor have moved.
pub fn apply_batch(root: &Path, canonical: &[u8], items: &[BatchItem]) -> Result<BatchOutcome, FilesError> {
    apply_fenced(root, None, canonical, items).map_err(|error| relative_error(root, error))
}
