use std::fs;
use std::path::PathBuf;

pub(crate) fn remove_made_folders(made: &[PathBuf]) {
    for folder in made.iter().rev() {
        let _ = fs::remove_dir(folder);
    }
}
