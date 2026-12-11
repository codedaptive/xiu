//! create_parent: make the folder a file is about to be written into.

use crate::FilesError;
use std::path::Path;

/// Something else may have removed the file's folder, so it is made again; a folder already there is left as it is.
/// Used only by the unfenced forms, which hold nothing to the root or walls; the fenced forms make their folders
/// through write_with_parents, which keeps them inside the walls. The one other folder a fenced batch makes is
/// `.xiu/batches` (write_record.rs), held to the root and not the walls, by design.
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
