use super::remove_made_folders::remove_made_folders;
use super::resolve_target::resolve_target;
use super::under_a_file::UNDER_A_FILE;
use crate::disk::{Disk, EntryKind};
use crate::{FilesError, RefusedWhy};
use std::io::{self, ErrorKind};
use std::path::{Path, PathBuf};

pub(crate) fn write_with_parents(
    disk: &dyn Disk,
    root: &Path,
    walls: Option<&str>,
    path: &Path,
    missing: &[PathBuf],
    follow: bool,
    write: impl FnOnce(&Path) -> Result<(), FilesError>,
) -> Result<Vec<PathBuf>, FilesError> {
    let mut made = Vec::new();
    let result = make_parents(disk, path, missing, &mut made)
        .and_then(|()| resolve_target(disk, root, walls, path, follow))
        .and_then(|target| write(&target));
    if let Err(error) = result {
        remove_made_folders(disk, &made);
        return Err(error);
    }
    Ok(made)
}

fn make_parents(disk: &dyn Disk, path: &Path, missing: &[PathBuf], made: &mut Vec<PathBuf>) -> Result<(), FilesError> {
    for folder in missing {
        match disk.create_dir(folder) {
            Ok(()) => made.push(folder.clone()),
            Err(source) if source.kind() == ErrorKind::AlreadyExists => match disk.symlink_metadata(folder) {
                Ok(entry) if entry.kind == EntryKind::Dir => {}
                Ok(_) => return Err(FilesError::refused_as(path, UNDER_A_FILE, RefusedWhy::Other)),
                Err(source) => return Err(folder_error(path, source)),
            },
            Err(source) => return Err(folder_error(path, source)),
        }
    }
    Ok(())
}

fn folder_error(path: &Path, source: io::Error) -> FilesError {
    FilesError::Disk { path: path.to_path_buf(), action: "create folder", source }
}
