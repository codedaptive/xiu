use super::{done_record_checked, file_changes, relative_error, resolve_sides};
use crate::disk::Disk;
use crate::record::FileChange;
use crate::walls::Fence;
use crate::FilesError;
use std::path::Path;

pub fn done_changes_on(
    disk: &dyn Disk,
    root: &Path,
    walls: Option<&str>,
    batch_id: &str,
) -> Result<Option<Vec<FileChange>>, FilesError> {
    let record = done_record_checked(disk, root, Fence { walls }, batch_id, |sides| {
        resolve_sides(disk, root, walls, sides)
    })
    .map_err(|error| relative_error(root, error))?;
    Ok(record.map(|record| record.files.iter().flat_map(file_changes).collect()))
}
