use super::done_changes_on;
use crate::disk::RealDisk;
use crate::record::FileChange;
use crate::FilesError;
use std::path::Path;

pub fn done_changes_within(
    root: &Path,
    walls: Option<&str>,
    batch_id: &str,
) -> Result<Option<Vec<FileChange>>, FilesError> {
    done_changes_on(&RealDisk, root, walls, batch_id)
}
