use super::{prepare_batch, relative_error, BatchItem, BatchOutcome};
use crate::disk::RealDisk;
use crate::walls::Fence;
use crate::FilesError;
use std::path::Path;

pub fn plan_batch_within(
    root: &Path,
    walls: Option<&str>,
    canonical: &[u8],
    items: &[BatchItem],
) -> Result<BatchOutcome, FilesError> {
    prepare_batch(&RealDisk, root, Fence { walls }, canonical, items)
        .map(|(_, outcome)| outcome)
        .map_err(|error| relative_error(root, error))
}
