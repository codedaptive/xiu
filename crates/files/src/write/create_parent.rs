//! create_parent: make the folder a file is about to be written into.

use crate::FilesError;
use std::path::Path;

/// Something else may have removed the file's folder, so it is made again; a folder already there is left as it is.
pub(crate) fn create_parent(path: &Path) -> Result<(), FilesError> {
    let Some(parent) = path.parent() else {
        return Ok(());
    };
    std::fs::create_dir_all(parent).map_err(|source| FilesError::Disk {
        path: path.to_path_buf(),
        action: "create the folder for",
        source,
    })
}
