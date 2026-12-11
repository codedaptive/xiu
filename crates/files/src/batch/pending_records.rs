//! pending_records: every batch record a killed run left `pending` in `.xiu/batches`, with its path, in path order.

use super::{batches_folder, read_held_record};
use crate::record::{BatchRecord, BatchState};
use crate::FilesError;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

pub(crate) fn pending_records(root: &Path) -> Result<Vec<(PathBuf, BatchRecord)>, FilesError> {
    let folder = batches_folder(root)?;
    let written = root.join(".xiu").join("batches");
    let disk = |source| FilesError::Disk { path: written.clone(), action: "read", source };
    let entries = match std::fs::read_dir(&folder) {
        Ok(entries) => entries,
        Err(source) if source.kind() == ErrorKind::NotFound => return Ok(Vec::new()),
        Err(source) => return Err(disk(source)),
    };
    let mut names = entries.map(|entry| entry.map(|entry| entry.file_name())).collect::<Result<Vec<_>, _>>().map_err(disk)?;
    names.retain(|name| Path::new(name).extension().is_some_and(|extension| extension == "json"));
    names.sort();
    let mut pending = Vec::new();
    for name in names {
        let path = written.join(&name);
        let record = read_held_record(root, &path)?;
        if let Some(record) = record.filter(|record| record.state == BatchState::Pending) {
            pending.push((path, record));
        }
    }
    Ok(pending)
}
