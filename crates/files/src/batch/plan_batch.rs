//! plan_batch: what apply_batch would change, with every item checked against the disk and nothing written.

use super::{prepare_batch, BatchItem, BatchOutcome};
use crate::FilesError;
use std::path::Path;

pub fn plan_batch(root: &Path, canonical: &[u8], items: &[BatchItem]) -> Result<BatchOutcome, FilesError> {
    prepare_batch(root, canonical, items).map(|(_, outcome)| outcome)
}
