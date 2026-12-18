use super::create_error::create_error;
use super::write_temp::write_temp;
use crate::FilesError;
use std::fs;
use std::io;
use std::path::Path;

pub(crate) fn create_atomic_with(
    path: &Path,
    bytes: &[u8],
    remove: impl FnOnce(&Path) -> io::Result<()>,
) -> Result<(), FilesError> {
    let temp = write_temp(path, bytes)?;
    let linked = fs::hard_link(&temp, path);
    let _ = remove(&temp);
    linked.map_err(|source| create_error(path, "create", source))
}
