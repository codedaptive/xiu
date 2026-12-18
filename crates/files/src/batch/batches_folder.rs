use crate::record::batches_path;
use crate::write::resolve_target::resolve_target;
use crate::FilesError;
use std::path::{Path, PathBuf};

pub(crate) fn batches_folder(root: &Path) -> Result<PathBuf, FilesError> {
    resolve_target(root, None, &batches_path(Path::new("")), true)
}
