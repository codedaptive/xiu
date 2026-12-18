use std::path::{Path, PathBuf};

pub(crate) fn batches_path(root: &Path) -> PathBuf {
    root.join(".xiu").join("batches")
}
