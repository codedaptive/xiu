use super::batches_parts::BATCHES_PARTS;
use std::path::{Path, PathBuf};

pub(crate) fn batches_path(root: &Path) -> PathBuf {
    let [xiu, batches] = BATCHES_PARTS;
    root.join(xiu).join(batches)
}
