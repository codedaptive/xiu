use super::{apply_batch_with_stop, BatchItem, BatchOutcome, EnvStopHook};
use crate::FilesError;
use std::path::Path;

pub fn apply_batch_within(
    root: &Path,
    walls: Option<&str>,
    canonical: &[u8],
    items: &[BatchItem],
) -> Result<BatchOutcome, FilesError> {
    apply_batch_with_stop(root, walls, canonical, items, Some(&EnvStopHook::from_env()))
}
