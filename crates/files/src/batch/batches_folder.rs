use crate::disk::Disk;
use crate::record::BATCHES_PARTS;
use crate::write::resolve_target::resolve_target;
use crate::FilesError;
use std::path::{Path, PathBuf};

pub(crate) fn batches_folder(disk: &dyn Disk, root: &Path) -> Result<PathBuf, FilesError> {
    resolve_target(disk, root, None, &PathBuf::from(BATCHES_PARTS.join("/")), true)
}
