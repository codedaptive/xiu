//! current_hash: a file's hash now, None when it is absent.

use crate::{hash_file, FilesError};
use std::path::Path;

pub(crate) fn current_hash(path: &Path) -> Result<Option<String>, FilesError> {
    match hash_file(path) {
        Ok(hash) => Ok(Some(hash)),
        Err(FilesError::Missing { .. }) => Ok(None),
        Err(error) => Err(error),
    }
}
