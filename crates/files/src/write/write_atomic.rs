use super::write_temp::write_temp;
use crate::disk::Disk;
use crate::FilesError;
use std::path::Path;

pub(crate) fn write_atomic(disk: &dyn Disk, path: &Path, bytes: &[u8]) -> Result<(), FilesError> {
    let temp = write_temp(disk, path, bytes)?;
    if let Ok(entry) = disk.metadata(path) {
        if let Err(source) = disk.set_mode(&temp, entry.mode) {
            return Err(discard(disk, &temp, path, "write", source));
        }
    }
    disk.rename(&temp, path).map_err(|source| discard(disk, &temp, path, "rename onto", source))
}

fn discard(disk: &dyn Disk, temp: &Path, path: &Path, action: &'static str, source: std::io::Error) -> FilesError {
    let _ = disk.remove_file(temp);
    FilesError::Disk { path: path.to_path_buf(), action, source }
}
