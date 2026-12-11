//! write_with_parents: make a write's missing parent folders, check the target again, then write; a failed call
//! removes only the folders it made.

use super::resolve_target::resolve_target;
use super::under_a_file::UNDER_A_FILE;
use crate::FilesError;
use std::fs;
use std::io::{self, ErrorKind};
use std::path::{Path, PathBuf};

/// Creates each folder in `missing` (absolute, shallowest first) one level at a time, resolves `path` (relative to
/// `root`, or absolute) against the root and walls again, following a final symlink only when `follow`, and calls
/// `write` with the resolved target. Answers the folders it made (absolute, shallowest first), so a caller undoing the
/// write later can remove them too.
///
/// A folder in `missing` that exists by then is used when it is a folder and Refused "is under a file, not a folder"
/// when it is a file or a symlink. When any step fails, the folders this call made are removed, deepest first, and
/// the first error is returned; folders it found are left. The re-check runs after the folders exist and before
/// `write` opens anything. A folder swapped for a link after the re-check is not seen. One swapped before it is
/// followed, and the re-check refuses it only when it leads outside the root or walls. Closing the window would need
/// a new dependency, and that is accepted.
pub(crate) fn write_with_parents(
    root: &Path,
    walls: Option<&str>,
    path: &Path,
    missing: &[PathBuf],
    follow: bool,
    write: impl FnOnce(&Path) -> Result<(), FilesError>,
) -> Result<Vec<PathBuf>, FilesError> {
    let mut made = Vec::new();
    let result = make_parents(path, missing, &mut made)
        .and_then(|()| resolve_target(root, walls, path, follow))
        .and_then(|target| write(&target));
    if let Err(error) = result {
        for folder in made.iter().rev() {
            // Ignored: a folder that is no longer empty (something was put in it meanwhile) is not this call's to
            // remove, and the error that stopped the call is the one worth reporting.
            let _ = fs::remove_dir(folder);
        }
        return Err(error);
    }
    Ok(made)
}

/// create_dir, never create_dir_all, so each folder made is known and only those are removed on failure.
fn make_parents(path: &Path, missing: &[PathBuf], made: &mut Vec<PathBuf>) -> Result<(), FilesError> {
    for folder in missing {
        match fs::create_dir(folder) {
            Ok(()) => made.push(folder.clone()),
            Err(source) if source.kind() == ErrorKind::AlreadyExists => match fs::symlink_metadata(folder) {
                Ok(metadata) if metadata.is_dir() => {}
                Ok(_) => return Err(FilesError::refused(path, UNDER_A_FILE)),
                Err(source) => return Err(disk(path, source)),
            },
            Err(source) => return Err(disk(path, source)),
        }
    }
    Ok(())
}

fn disk(path: &Path, source: io::Error) -> FilesError {
    FilesError::Disk { path: path.to_path_buf(), action: "create folder", source }
}
