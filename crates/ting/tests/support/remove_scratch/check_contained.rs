use std::fs;
use std::path::Path;

pub fn check_contained(root: &Path, created: &Path, path: &Path) -> Result<(), String> {
    let refuse = |reason: String| Err(format!("refused to remove {}: {reason}", path.display()));
    if path != created {
        return refuse(format!("the folder created is {}", created.display()));
    }
    if path.parent() != Some(root) {
        return refuse(format!("not directly under {}", root.display()));
    }
    match fs::symlink_metadata(path) {
        Err(e) => refuse(e.to_string()),
        Ok(metadata) if metadata.is_symlink() => refuse("it is a symlink".into()),
        Ok(metadata) if !metadata.is_dir() => refuse("it is not a folder".into()),
        Ok(_) => Ok(()),
    }
}
