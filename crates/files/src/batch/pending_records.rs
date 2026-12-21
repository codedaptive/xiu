use super::{batches_folder, read_held_record};
use crate::disk::Disk;
use crate::record::{batches_path, BatchRecord, BatchState};
use crate::FilesError;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

pub(crate) fn pending_records(disk: &dyn Disk, root: &Path) -> Result<Vec<(PathBuf, BatchRecord)>, FilesError> {
    let folder = batches_folder(disk, root)?;
    let written = batches_path(root);
    let mut names = match disk.read_dir(&folder) {
        Ok(entries) => entries,
        Err(source) if source.kind() == ErrorKind::NotFound => return Ok(Vec::new()),
        Err(source) => return Err(FilesError::Disk { path: written, action: "read", source }),
    };
    names.retain(|name| Path::new(name).extension().is_some_and(|extension| extension == "json"));
    names.sort();
    let mut pending = Vec::new();
    for name in names {
        let path = written.join(&name);
        let record = read_held_record(disk, root, &path)?;
        if let Some(record) = record.filter(|record| record.state == BatchState::Pending) {
            pending.push((path, record));
        }
    }
    Ok(pending)
}
