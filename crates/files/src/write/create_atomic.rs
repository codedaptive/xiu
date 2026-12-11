//! create_atomic: create a new file whole or not at all, never replacing one that exists.

use super::create_atomic_with::create_atomic_with;
use crate::FilesError;
use std::fs;
use std::path::Path;

/// Deprecated: use create_atomic_within; removed once edits, cli and refactor have moved.
pub fn create_atomic(path: &Path, bytes: &[u8]) -> Result<(), FilesError> {
    create_atomic_with(path, bytes, |temp| fs::remove_file(temp))
}
