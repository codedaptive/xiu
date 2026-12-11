//! plan_batch_within: what apply_batch_within would change, with every item checked against the root, the walls and
//! the disk, and nothing written.

use super::{prepare_batch, relative_error, BatchItem, BatchOutcome};
use crate::walls::Fence;
use crate::FilesError;
use std::path::Path;

/// `walls` is the CODETEAM_ZONE_WALLS value from the caller. An error names its path relative to `root`.
pub fn plan_batch_within(
    root: &Path,
    walls: Option<&str>,
    canonical: &[u8],
    items: &[BatchItem],
) -> Result<BatchOutcome, FilesError> {
    prepare_batch(root, Some(Fence { walls }), canonical, items)
        .map(|(_, outcome)| outcome)
        .map_err(|error| relative_error(root, error))
}
