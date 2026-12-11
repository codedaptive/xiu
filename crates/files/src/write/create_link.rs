//! create_link: make a symlink at `path` whose target text is `text`, refusing a path that already holds anything.

use crate::FilesError;
use std::path::Path;

/// The parent folder must exist already. The text is written as given and never read through. Off Unix no link is
/// made: the call is Refused.
#[cfg(unix)]
pub(crate) fn create_link(path: &Path, text: &Path) -> Result<(), FilesError> {
    std::os::unix::fs::symlink(text, path).map_err(|source| match source.kind() {
        // Not following links, as prepare_target does: only a real folder sets the flag; a link to one, or an entry
        // gone by now, is a plain Exists.
        std::io::ErrorKind::AlreadyExists => match std::fs::symlink_metadata(path) {
            Ok(metadata) if metadata.is_dir() => FilesError::exists_folder(path),
            _ => FilesError::exists(path),
        },
        _ => FilesError::Disk { path: path.to_path_buf(), action: "create the link", source },
    })
}

#[cfg(not(unix))]
pub(crate) fn create_link(path: &Path, _text: &Path) -> Result<(), FilesError> {
    Err(super::link_unsupported::link_unsupported(path))
}
