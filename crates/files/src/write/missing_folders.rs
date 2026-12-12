//! missing_folders: the folders a resolved target's parent chain lacks, and whether a file stands among them.

use crate::FilesError;
use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

/// The folders missing above `target` (resolve_target's answer for `path`), absolute and shallowest first, and
/// whether the walk met a parent that is not a folder. It walks up from the target's parent without following links
/// until it meets a folder. The resolved target's existing ancestors are canonical, so a symlink met here is not a
/// folder the form could write under: it counts as a file met, as a file does. When a file is met the walk stops
/// there and the list holds only the missing folders below it, shallowest first; no caller uses it then. A parent
/// that cannot be read for another reason is a Disk error naming `path`. Reads only.
pub(crate) fn missing_folders(path: &Path, target: &Path) -> Result<(Vec<PathBuf>, bool), FilesError> {
    let mut missing = Vec::new();
    let mut file_met = false;
    for ancestor in target.ancestors().skip(1) {
        match fs::symlink_metadata(ancestor) {
            Ok(metadata) if metadata.is_dir() => break,
            Ok(_) => {
                file_met = true;
                break;
            }
            Err(source) if matches!(source.kind(), ErrorKind::NotFound | ErrorKind::NotADirectory) => {
                missing.push(ancestor.to_path_buf());
            }
            Err(source) => return Err(FilesError::Disk { path: path.to_path_buf(), action: "resolve", source }),
        }
    }
    missing.reverse();
    Ok((missing, file_met))
}
