use super::found_at::found_at;
use crate::disk::Disk;
use crate::FilesError;
use std::io::{Error, ErrorKind};
use std::path::Path;

pub(crate) fn create_error(disk: &dyn Disk, path: &Path, action: &'static str, source: Error) -> FilesError {
    match source.kind() {
        ErrorKind::AlreadyExists => match found_at(disk, path) {
            Ok(Some(true)) => FilesError::exists_folder(path),
            _ => FilesError::exists(path),
        },
        _ => FilesError::Disk { path: path.to_path_buf(), action, source },
    }
}
