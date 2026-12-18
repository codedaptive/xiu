use crate::disk::RealDisk;
use crate::write::temp_prefix::temp_prefix;
use crate::{delete_file, FilesError};
use std::io::ErrorKind;
use std::path::Path;

pub(crate) fn sweep_temps(target: &Path) -> Result<(), FilesError> {
    let (Some(folder), Some(name)) = (target.parent(), target.file_name()) else {
        return Ok(());
    };
    let prefix = temp_prefix(name);
    let disk = |source| FilesError::Disk { path: folder.to_path_buf(), action: "read", source };
    let entries = match std::fs::read_dir(folder) {
        Ok(entries) => entries,
        Err(source) if source.kind() == ErrorKind::NotFound => return Ok(()),
        Err(source) => return Err(disk(source)),
    };
    for entry in entries {
        let entry = entry.map_err(disk)?;
        if entry.file_name().as_encoded_bytes().starts_with(prefix.as_encoded_bytes()) {
            delete_file(&RealDisk, &entry.path())?;
        }
    }
    Ok(())
}
