use crate::disk::Disk;
use crate::FilesError;
use std::io::ErrorKind;
use std::path::Path;

pub(crate) fn delete_file(disk: &dyn Disk, path: &Path) -> Result<(), FilesError> {
    disk.remove_file(path).map_err(|source| match source.kind() {
        ErrorKind::NotFound => FilesError::Missing { path: path.to_path_buf() },
        _ => FilesError::Disk { path: path.to_path_buf(), action: "delete", source },
    })
}
