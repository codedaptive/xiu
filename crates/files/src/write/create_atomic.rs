//! create_atomic: create a new file whole or not at all, never replacing one that exists.

use super::create_atomic_with::create_atomic_with;
use crate::FilesError;
use std::fs;
use std::path::Path;

/// The no-clobber create behind create_atomic_made and the batch's record and apply steps, with no root, walls or
/// symlink checks of its own.
pub(crate) fn create_atomic(path: &Path, bytes: &[u8]) -> Result<(), FilesError> {
    create_atomic_with(path, bytes, |temp| fs::remove_file(temp))
}
