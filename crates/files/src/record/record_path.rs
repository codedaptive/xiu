use super::batches_path;
use crate::FilesError;
use std::path::{Path, PathBuf};

pub(crate) fn record_path(root: &Path, batch_id: &str) -> Result<PathBuf, FilesError> {
    let path = batches_path(root).join(format!("{batch_id}.json"));
    let well_formed = batch_id.len() == 64 && batch_id.bytes().all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f'));
    if well_formed {
        Ok(path)
    } else {
        Err(FilesError::refused(&path, "no batch record"))
    }
}
