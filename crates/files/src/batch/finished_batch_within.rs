use super::{done_record_within, file_changes, relative_error};
use crate::walls::Fence;
use crate::{hash_bytes, Disk, FileChange, FilesError};
use std::path::Path;

pub fn finished_batch_within(
    disk: &dyn Disk,
    root: &Path,
    walls: Option<&str>,
    canonical: &[u8],
) -> Result<Option<Vec<FileChange>>, FilesError> {
    done_record_within(disk, root, Fence { walls }, &hash_bytes(canonical))
        .map_err(|error| relative_error(root, error))
        .map(|record| record.map(|record| record.files.iter().flat_map(file_changes).collect()))
}
