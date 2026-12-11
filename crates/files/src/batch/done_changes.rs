//! done_changes: the file changes a finished batch made, read from its done record, for a caller's repeat check.

use super::{file_changes, finished_record, relative_error};
use crate::record::FileChange;
use crate::{hash_bytes, FilesError};
use std::path::Path;

/// Ok(None) when the batch has no done record or a file it changed no longer holds what the batch left. The changes
/// are listed in record order, a Move as two entries (see file_changes). An error names its path relative to `root`.
pub fn done_changes(root: &Path, canonical: &[u8]) -> Result<Option<Vec<FileChange>>, FilesError> {
    let record = finished_record(root, None, &hash_bytes(canonical)).map_err(|error| relative_error(root, error))?;
    Ok(record.map(|record| record.files.iter().flat_map(file_changes).collect()))
}
