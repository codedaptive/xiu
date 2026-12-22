use super::{done_record_checked, file_changes, relative_error, resolve_sides};
use crate::walls::Fence;
use crate::{hash_bytes, Disk, FileChange, FilesError};
use std::path::Path;

pub fn finished_batch_within(
    disk: &dyn Disk,
    root: &Path,
    walls: Option<&str>,
    canonical: &[u8],
) -> Result<Option<Vec<FileChange>>, FilesError> {
    done_record_checked(disk, root, Fence { walls }, &hash_bytes(canonical), |sides| {
        resolve_sides(disk, root, walls, sides)
    })
    .map_err(|error| relative_error(root, error))
    .map(|record| record.map(|record| record.files.iter().flat_map(file_changes).collect()))
}
