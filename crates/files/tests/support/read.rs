use std::fs;
use std::path::Path;

pub fn read(root: &Path, path: &str) -> Option<Vec<u8>> {
    match fs::read(root.join(path)) {
        Ok(bytes) => Some(bytes),
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => None,
        Err(err) => panic!("reading {path}: {err}"),
    }
}
