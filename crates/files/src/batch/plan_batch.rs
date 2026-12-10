//! plan_batch: what apply_batch would change, with every item checked against the disk and nothing written.

use super::{prepare_batch, relative_error, BatchItem, BatchOutcome};
use crate::FilesError;
use std::path::Path;

/// An error names its path relative to `root`.
pub fn plan_batch(root: &Path, canonical: &[u8], items: &[BatchItem]) -> Result<BatchOutcome, FilesError> {
    prepare_batch(root, canonical, items).map(|(_, outcome)| outcome).map_err(|error| relative_error(root, error))
}
