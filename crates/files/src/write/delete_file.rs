//! delete_file: remove a file, or say why it could not be removed.

use crate::FilesError;
use std::io::ErrorKind;
use std::path::Path;

/// The bare removal behind delete_file_within, sweep_temps and the batch's apply, recover and restore steps: NotFound
/// is Missing, anything else is Disk "delete".
pub(crate) fn delete_file(path: &Path) -> Result<(), FilesError> {
    std::fs::remove_file(path).map_err(|source| match source.kind() {
        ErrorKind::NotFound => FilesError::Missing { path: path.to_path_buf() },
        _ => FilesError::Disk { path: path.to_path_buf(), action: "delete", source },
    })
}
