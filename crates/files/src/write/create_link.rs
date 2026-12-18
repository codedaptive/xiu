#[cfg(unix)]
use super::create_error::create_error;
use crate::FilesError;
use std::path::Path;

#[cfg(unix)]
pub(crate) fn create_link(path: &Path, text: &Path) -> Result<(), FilesError> {
    std::os::unix::fs::symlink(text, path).map_err(|source| create_error(path, "create the link", source))
}

#[cfg(not(unix))]
pub(crate) fn create_link(path: &Path, _text: &Path) -> Result<(), FilesError> {
    Err(super::link_unsupported::link_unsupported(path))
}
