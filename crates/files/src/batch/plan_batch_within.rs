use super::{plan_batch_on, BatchItem, BatchOutcome};
use crate::disk::RealDisk;
use crate::FilesError;
use std::path::Path;

pub fn plan_batch_within(
    root: &Path,
    walls: Option<&str>,
    canonical: &[u8],
    items: &[BatchItem],
) -> Result<BatchOutcome, FilesError> {
    plan_batch_on(&RealDisk, root, walls, canonical, items)
}
