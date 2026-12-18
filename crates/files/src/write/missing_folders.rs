use crate::disk::{Disk, EntryKind};
use crate::FilesError;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

pub(crate) fn missing_folders(
    disk: &dyn Disk,
    path: &Path,
    target: &Path,
) -> Result<(Vec<PathBuf>, bool), FilesError> {
    let mut missing = Vec::new();
    let mut file_met = false;
    for ancestor in target.ancestors().skip(1) {
        match disk.symlink_metadata(ancestor) {
            Ok(entry) if entry.kind == EntryKind::Dir => break,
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
