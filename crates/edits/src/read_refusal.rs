use crate::EditSymbolRefusal;
use files::FilesError;
use std::path::Path;

pub(crate) fn read_refusal(error: FilesError, file: &Path) -> EditSymbolRefusal {
    match error {
        FilesError::Disk { action, source, .. } => {
            EditSymbolRefusal::Disk(FilesError::Disk { path: file.to_path_buf(), action, source })
        }
        other => EditSymbolRefusal::Disk(other),
    }
}
