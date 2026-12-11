//! read_current: a file's bytes as they are now, or `None` when it does not exist.

use crate::FilesError;
use std::io::{self, ErrorKind};
use std::path::Path;

// A child of this file so it reaches the private `classify`.
#[cfg(test)]
#[path = "read_current_tests.rs"]
mod read_current_tests;

/// The file's bytes as they are now, or `None` when it does not exist. A symlink is followed: its target's bytes are
/// read, and a dangling link reads as `None`. Any other read failure is a disk error (exit 5).
pub fn read_current(path: &Path) -> Result<Option<Vec<u8>>, FilesError> {
    classify(path, std::fs::read(path))
}

/// Sorts a read's result into bytes, absent or a disk error; kept apart from the read so it is tested without a disk.
fn classify(path: &Path, read: io::Result<Vec<u8>>) -> Result<Option<Vec<u8>>, FilesError> {
    match read {
        Ok(bytes) => Ok(Some(bytes)),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(None),
        Err(source) => Err(FilesError::Disk { path: path.to_path_buf(), action: "read", source }),
    }
}
