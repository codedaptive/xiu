use super::{apply_batch_with_stop_on, BatchItem, BatchOutcome, StopHook};
use crate::disk::RealDisk;
use crate::FilesError;
use std::path::Path;

pub fn apply_batch_with_stop(
    root: &Path,
    walls: Option<&str>,
    canonical: &[u8],
    items: &[BatchItem],
    stop: Option<&dyn StopHook>,
) -> Result<BatchOutcome, FilesError> {
    apply_batch_with_stop_on(&RealDisk, root, walls, canonical, items, stop)
}
