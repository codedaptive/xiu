use std::fs;
use std::path::{Path, PathBuf};

pub fn records(root: &Path) -> Vec<PathBuf> {
    let dir = root.join(".xiu/batches");
    if !dir.exists() {
        return Vec::new();
    }
    let mut paths: Vec<_> = fs::read_dir(dir).unwrap().map(|entry| entry.unwrap().path())
        .filter(|path| path.extension().is_some_and(|ext| ext == "json")).collect();
    paths.sort();
    paths
}
