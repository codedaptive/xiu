//! pending_records: every batch record a killed run left `pending` in `.xiu/batches`, with its path, in path order.

use crate::record::{read_record, BatchRecord, BatchState};
use crate::FilesError;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

/// No `.xiu/batches` folder gives an empty list; a record that does not parse is Refused.
pub(crate) fn pending_records(root: &Path) -> Result<Vec<(PathBuf, BatchRecord)>, FilesError> {
    let folder = root.join(".xiu").join("batches");
    let disk = |source| FilesError::Disk { path: folder.clone(), action: "read", source };
    let entries = match std::fs::read_dir(&folder) {
        Ok(entries) => entries,
        Err(source) if source.kind() == ErrorKind::NotFound => return Ok(Vec::new()),
        Err(source) => return Err(disk(source)),
    };
    let mut paths = entries.map(|entry| entry.map(|entry| entry.path())).collect::<Result<Vec<_>, _>>().map_err(disk)?;
    paths.retain(|path| path.extension().is_some_and(|extension| extension == "json"));
    paths.sort();
    let mut pending = Vec::new();
    for path in paths {
        // None: the record went between listing and reading, so there is nothing left to recover.
        if let Some(record) = read_record(&path)?.filter(|record| record.state == BatchState::Pending) {
            pending.push((path, record));
        }
    }
    Ok(pending)
}
