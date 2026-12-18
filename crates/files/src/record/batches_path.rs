use std::path::{Path, PathBuf};

pub(crate) const BATCHES_PARTS: [&str; 2] = [".xiu", "batches"];

pub(crate) fn batches_path(root: &Path) -> PathBuf {
    let [xiu, batches] = BATCHES_PARTS;
    root.join(xiu).join(batches)
}
