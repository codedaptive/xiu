use super::temp_prefix::temp_prefix;
use crate::disk::Disk;
use crate::FilesError;
use std::io::{self, ErrorKind};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

static NEXT_TEMP: AtomicU64 = AtomicU64::new(0);

pub(crate) fn write_temp(disk: &dyn Disk, target: &Path, bytes: &[u8]) -> Result<PathBuf, FilesError> {
    let disk_error = |source| FilesError::Disk { path: target.to_path_buf(), action: "write", source };
    let name = target
        .file_name()
        .ok_or_else(|| disk_error(io::Error::new(ErrorKind::InvalidInput, "the path names no file")))?;
    let mut temp_name = temp_prefix(name);
    temp_name.push(format!("{}-{}", std::process::id(), NEXT_TEMP.fetch_add(1, Ordering::Relaxed)));
    let temp = target.with_file_name(temp_name);
    disk.write_new(&temp, bytes).map_err(disk_error)?;
    Ok(temp)
}
