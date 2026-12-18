use crate::disk::RealDisk;
use crate::record::BATCHES_PARTS;
use crate::write::resolve_target::resolve_target;
use crate::FilesError;
use std::path::{Path, PathBuf};

pub(crate) fn batches_folder(root: &Path) -> Result<PathBuf, FilesError> {
    resolve_target(&RealDisk, root, None, &PathBuf::from(BATCHES_PARTS.join("/")), true)
}
