//! create_atomic_with: create_atomic with the temp remover passed in, so a test can make the removal fail.

use super::write_temp::write_temp;
use crate::FilesError;
use std::fs;
use std::io::{self, ErrorKind};
use std::path::Path;

/// Creates `path` whole or not at all through a hard link from a temp file, then removes the temp with `remove`.
pub(crate) fn create_atomic_with(
    path: &Path,
    bytes: &[u8],
    remove: impl FnOnce(&Path) -> io::Result<()>,
) -> Result<(), FilesError> {
    let temp = write_temp(path, bytes)?;
    // A hard link fails if the target exists, so a file created since the caller looked is never clobbered.
    let linked = fs::hard_link(&temp, path);
    // Ignored: once the link succeeded the target is whole, so the call returns Ok; a temp that could not be
    // removed is left under its .xiu-tmp- name. When the link failed, the link error is the one worth reporting.
    let _ = remove(&temp);
    linked.map_err(|source| match source.kind() {
        // Not following links, as prepare_target does: only a real folder sets the flag; a link to one, or an entry
        // gone by now, is a plain Exists.
        ErrorKind::AlreadyExists => match fs::symlink_metadata(path) {
            Ok(metadata) if metadata.is_dir() => FilesError::exists_folder(path),
            _ => FilesError::exists(path),
        },
        _ => FilesError::Disk { path: path.to_path_buf(), action: "create", source },
    })
}
