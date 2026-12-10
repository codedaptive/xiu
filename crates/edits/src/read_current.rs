use files::FilesError;
use std::io::ErrorKind;
use std::path::Path;

/// The file's bytes as they are now, or `None` when it does not exist. Any other read failure is a disk error
/// (exit 5).
pub fn read_current(path: &Path) -> Result<Option<Vec<u8>>, FilesError> {
    match std::fs::read(path) {
        Ok(bytes) => Ok(Some(bytes)),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(None),
        Err(source) => Err(FilesError::Disk { path: path.to_path_buf(), action: "read", source }),
    }
}
