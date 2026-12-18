use crate::disk::Disk;
use crate::write::temp_prefix::temp_prefix;
use crate::{delete_file, FilesError};
use std::io::ErrorKind;
use std::path::Path;

pub(crate) fn sweep_temps(disk: &dyn Disk, target: &Path) -> Result<(), FilesError> {
    let (Some(folder), Some(name)) = (target.parent(), target.file_name()) else {
        return Ok(());
    };
    let prefix = temp_prefix(name);
    let names = match disk.read_dir(folder) {
        Ok(entries) => entries,
        Err(source) if source.kind() == ErrorKind::NotFound => return Ok(()),
        Err(source) => return Err(FilesError::Disk { path: folder.to_path_buf(), action: "read", source }),
    };
    for name in names {
        if name.as_encoded_bytes().starts_with(prefix.as_encoded_bytes()) {
            delete_file(disk, &folder.join(name))?;
        }
    }
    Ok(())
}
