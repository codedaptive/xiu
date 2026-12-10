//! restore_side: put one side back as it was before its batch: its old bytes written whole, or the file deleted.

use super::Side;
use crate::{delete_file, write_atomic, FilesError};
use std::path::Path;

pub(crate) fn restore_side(root: &Path, side: &Side) -> Result<(), FilesError> {
    let path = root.join(&side.path);
    let Some(bytes) = &side.old_bytes else {
        return delete_file(&path);
    };
    // A move or delete may have left the old folder empty, and something else may have removed it since.
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|source| FilesError::Disk {
            path: path.clone(),
            action: "create the folder for",
            source,
        })?;
    }
    write_atomic(&path, bytes)
}
