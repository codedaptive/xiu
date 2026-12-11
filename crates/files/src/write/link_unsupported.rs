//! link_unsupported: the refusal for a symlink this platform cannot make again.

use crate::FilesError;
use std::path::Path;

/// Off Unix no link is made, so a step that would need one is Refused with this one reason.
pub(crate) fn link_unsupported(path: &Path) -> FilesError {
    FilesError::Refused { path: path.to_path_buf(), reason: "cannot restore a link on this platform".to_string() }
}
