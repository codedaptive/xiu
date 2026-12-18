use super::remove_made_folders::remove_made_folders;
use super::resolve_target::resolve_target;
use super::under_a_file::UNDER_A_FILE;
use crate::disk::RealDisk;
use crate::FilesError;
use std::fs;
use std::io::{self, ErrorKind};
use std::path::{Path, PathBuf};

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
        .and_then(|()| resolve_target(&RealDisk, root, walls, path, follow))
        .and_then(|target| write(&target));
    if let Err(error) = result {
        remove_made_folders(&made);
        return Err(error);
    }
    Ok(made)
}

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
