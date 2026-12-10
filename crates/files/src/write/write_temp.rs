//! write_temp: the new bytes in a fresh temp file beside the target, synced to disk, ready to move into place.

use crate::FilesError;
use std::ffi::OsString;
use std::fs::{self, OpenOptions};
use std::io::{self, ErrorKind, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

static NEXT_TEMP: AtomicU64 = AtomicU64::new(0);

/// The temp file sits in the target's own folder so the rename or link that follows stays on one file system.
pub(crate) fn write_temp(target: &Path, bytes: &[u8]) -> Result<PathBuf, FilesError> {
    let disk = |source| FilesError::Disk { path: target.to_path_buf(), action: "write", source };
    let name = target
        .file_name()
        .ok_or_else(|| disk(io::Error::new(ErrorKind::InvalidInput, "the path names no file")))?;
    // The process id keeps two runs apart; the counter keeps this run's writes apart.
    let mut temp_name = OsString::from(".");
    temp_name.push(name);
    temp_name.push(format!(".xiu-tmp-{}-{}", std::process::id(), NEXT_TEMP.fetch_add(1, Ordering::Relaxed)));
    let temp = target.with_file_name(temp_name);
    let mut file = OpenOptions::new().write(true).create_new(true).open(&temp).map_err(disk)?;
    if let Err(source) = file.write_all(bytes).and_then(|()| file.flush()).and_then(|()| file.sync_all()) {
        // Closed before removing: Windows cannot remove a file that is still open.
        drop(file);
        // Ignored: the write error is the one worth reporting, and a failed removal has nothing better to say.
        let _ = fs::remove_file(&temp);
        return Err(disk(source));
    }
    Ok(temp)
}
