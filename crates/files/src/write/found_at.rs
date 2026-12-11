//! found_at: what is at a location, looked at without following a final symlink.

use std::fs;
use std::io::{self, ErrorKind};
use std::path::Path;

/// None when nothing is at `location`; otherwise whether it is a folder. A final symlink is not followed, so a link
/// to a folder, or a dangling link, is Some(false). Any error other than NotFound is returned.
pub(crate) fn found_at(location: &Path) -> io::Result<Option<bool>> {
    match fs::symlink_metadata(location) {
        Ok(metadata) => Ok(Some(metadata.is_dir())),
        Err(source) if source.kind() == ErrorKind::NotFound => Ok(None),
        Err(source) => Err(source),
    }
}
