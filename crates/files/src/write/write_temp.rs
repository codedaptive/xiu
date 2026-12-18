use super::temp_prefix::temp_prefix;
use crate::FilesError;
use std::fs::{self, OpenOptions};
use std::io::{self, ErrorKind, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

static NEXT_TEMP: AtomicU64 = AtomicU64::new(0);

pub(crate) fn write_temp(target: &Path, bytes: &[u8]) -> Result<PathBuf, FilesError> {
    let disk = |source| FilesError::Disk { path: target.to_path_buf(), action: "write", source };
    let name = target
        .file_name()
        .ok_or_else(|| disk(io::Error::new(ErrorKind::InvalidInput, "the path names no file")))?;
    let mut temp_name = temp_prefix(name);
    temp_name.push(format!("{}-{}", std::process::id(), NEXT_TEMP.fetch_add(1, Ordering::Relaxed)));
    let temp = target.with_file_name(temp_name);
    let mut file = OpenOptions::new().write(true).create_new(true).open(&temp).map_err(disk)?;
    if let Err(source) = file.write_all(bytes).and_then(|()| file.flush()).and_then(|()| file.sync_all()) {
        drop(file);
        let _ = fs::remove_file(&temp);
        return Err(disk(source));
    }
    Ok(temp)
}
