use std::fs;
use std::path::{Path, PathBuf};

pub fn temp_files(root: &Path) -> Vec<PathBuf> {
    let mut found = Vec::new();
    for entry in fs::read_dir(root).unwrap() {
        let entry = entry.unwrap();
        let path = entry.path();
        if entry.file_type().unwrap().is_dir() {
            found.extend(temp_files(&path));
        } else if entry.file_name().to_string_lossy().contains(".xiu-tmp-") {
            found.push(path);
        }
    }
    found.sort();
    found
}
