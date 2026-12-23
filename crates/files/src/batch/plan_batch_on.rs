use super::{prepare_batch, relative_error, BatchItem, BatchOutcome};
use crate::disk::Disk;
use crate::walls::Fence;
use crate::FilesError;
use std::path::Path;

pub fn plan_batch_on(
    disk: &dyn Disk,
    root: &Path,
    walls: Option<&str>,
    canonical: &[u8],
    items: &[BatchItem],
) -> Result<BatchOutcome, FilesError> {
    prepare_batch(disk, root, Fence { walls }, canonical, items)
        .map(|(_, outcome)| outcome)
        .map_err(|error| relative_error(root, error))
}
