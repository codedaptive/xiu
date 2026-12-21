use super::{apply_fenced, relative_error, BatchItem, BatchOutcome, StopHook};
use crate::disk::RealDisk;
use crate::walls::Fence;
use crate::FilesError;
use std::path::Path;

pub fn apply_batch_with_stop(
    root: &Path,
    walls: Option<&str>,
    canonical: &[u8],
    items: &[BatchItem],
    stop: Option<&dyn StopHook>,
) -> Result<BatchOutcome, FilesError> {
    apply_fenced(&RealDisk, root, Fence { walls }, canonical, items, stop).map_err(|error| relative_error(root, error))
}
