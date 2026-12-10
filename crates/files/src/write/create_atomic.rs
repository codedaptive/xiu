//! create_atomic: create a new file whole or not at all, never replacing one that exists.

use super::write_temp::write_temp;
use crate::FilesError;
use std::fs;
use std::io::ErrorKind;
use std::path::Path;

pub fn create_atomic(path: &Path, bytes: &[u8]) -> Result<(), FilesError> {
    let temp = write_temp(path, bytes)?;
    // A hard link fails if the target exists, so a file created since the caller looked is never clobbered.
    let linked = fs::hard_link(&temp, path);
    let removed = fs::remove_file(&temp);
    // If the link succeeded but the temp could not be removed, the file exists and the error names the temp.
    match linked {
        Err(source) if source.kind() == ErrorKind::AlreadyExists => {
            Err(FilesError::Exists { path: path.to_path_buf() })
        }
        Err(source) => Err(FilesError::Disk { path: path.to_path_buf(), action: "create", source }),
        Ok(()) => removed.map_err(|source| FilesError::Disk { path: temp, action: "delete", source }),
    }
}
