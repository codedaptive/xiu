//! write_atomic: replace or create a file whole or not at all, by renaming a synced temp file over it.
//! A symlink at `path` is itself replaced by a regular file; batch recovery removes a temp a kill leaves beside a batch's file.

use super::write_temp::write_temp;
use crate::FilesError;
use std::fs;
use std::path::Path;

/// The bare write behind write_atomic_made and the batch's record, apply and restore steps; it keeps the target's mode.
/// It does no root, walls or symlink checks, so callers check the path first.
pub(crate) fn write_atomic(path: &Path, bytes: &[u8]) -> Result<(), FilesError> {
    let temp = write_temp(path, bytes)?;
    // The rename replaces the target's inode, so its mode would be lost (an executable script would stop being one).
    if let Ok(metadata) = fs::metadata(path) {
        if let Err(source) = fs::set_permissions(&temp, metadata.permissions()) {
            return Err(discard(&temp, path, "write", source));
        }
    }
    // On Windows std's rename replaces an existing file on the same volume, as it does on unix.
    fs::rename(&temp, path).map_err(|source| discard(&temp, path, "rename onto", source))
}

fn discard(temp: &Path, path: &Path, action: &'static str, source: std::io::Error) -> FilesError {
    // Ignored: the error that stopped the write is the one worth reporting.
    let _ = fs::remove_file(temp);
    FilesError::Disk { path: path.to_path_buf(), action, source }
}
