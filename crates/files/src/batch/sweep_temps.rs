//! sweep_temps: remove the temp files a killed atomic write left beside a file (`.<file name>.xiu-tmp-*`).

use crate::{delete_file, FilesError};
use std::ffi::OsString;
use std::io::ErrorKind;
use std::path::Path;

/// A missing folder has no temps, so it is not an error.
pub(crate) fn sweep_temps(target: &Path) -> Result<(), FilesError> {
    let (Some(folder), Some(name)) = (target.parent(), target.file_name()) else {
        return Ok(());
    };
    // The prefix write_temp names its temp files with.
    let mut prefix = OsString::from(".");
    prefix.push(name);
    prefix.push(".xiu-tmp-");
    let disk = |source| FilesError::Disk { path: folder.to_path_buf(), action: "read", source };
    let entries = match std::fs::read_dir(folder) {
        Ok(entries) => entries,
        Err(source) if source.kind() == ErrorKind::NotFound => return Ok(()),
        Err(source) => return Err(disk(source)),
    };
    for entry in entries {
        let entry = entry.map_err(disk)?;
        if entry.file_name().as_encoded_bytes().starts_with(prefix.as_encoded_bytes()) {
            delete_file(&entry.path())?;
        }
    }
    Ok(())
}
