//! pending_records: every batch record a killed run left `pending` in `.xiu/batches`, with its path, in path order.

use super::batches_folder;
use crate::record::{read_record, BatchRecord, BatchState};
use crate::walls::Fence;
use crate::FilesError;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

/// Records are read from the folder batches_folder resolves (a refusal there is returned as is) and each is
/// returned, and named in any error, at its as-written path `root/.xiu/batches/<name>`, so callers can name it
/// relative to `root`. No folder gives an empty list; a record that does not parse is Refused.
pub(crate) fn pending_records(
    root: &Path,
    fence: Option<Fence<'_>>,
) -> Result<Vec<(PathBuf, BatchRecord)>, FilesError> {
    let folder = batches_folder(root, fence)?;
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
        let record = read_record(&folder.join(&name)).map_err(|error| match error {
            FilesError::Refused { reason, .. } => FilesError::Refused { path: path.clone(), reason },
            FilesError::Disk { action, source, .. } => FilesError::Disk { path: path.clone(), action, source },
            other => other,
        })?;
        // None: the record went between listing and reading, so there is nothing left to recover.
        if let Some(record) = record.filter(|record| record.state == BatchState::Pending) {
            pending.push((path, record));
        }
    }
    Ok(pending)
}
