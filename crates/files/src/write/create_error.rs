use super::found_at::found_at;
use crate::disk::RealDisk;
use crate::FilesError;
use std::io::{Error, ErrorKind};
use std::path::Path;

pub(crate) fn create_error(path: &Path, action: &'static str, source: Error) -> FilesError {
    match source.kind() {
        ErrorKind::AlreadyExists => match found_at(&RealDisk, path) {
            Ok(Some(true)) => FilesError::exists_folder(path),
            _ => FilesError::exists(path),
        },
        _ => FilesError::Disk { path: path.to_path_buf(), action, source },
    }
}
