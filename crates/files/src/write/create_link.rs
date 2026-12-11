//! create_link: make a symlink at `path` whose target text is `text`, refusing a path that already holds anything.

use crate::FilesError;
use std::path::Path;

/// The parent folder must exist already. The text is written as given and never read through. Off Unix no link is
/// made: the call is Refused.
#[cfg(unix)]
pub(crate) fn create_link(path: &Path, text: &Path) -> Result<(), FilesError> {
    std::os::unix::fs::symlink(text, path).map_err(|source| match source.kind() {
        std::io::ErrorKind::AlreadyExists => FilesError::Exists { path: path.to_path_buf() },
        _ => FilesError::Disk { path: path.to_path_buf(), action: "create the link", source },
    })
}

#[cfg(not(unix))]
pub(crate) fn create_link(path: &Path, _text: &Path) -> Result<(), FilesError> {
    Err(FilesError::Refused {
        path: path.to_path_buf(),
        reason: "cannot restore a link on this platform".to_string(),
    })
}
