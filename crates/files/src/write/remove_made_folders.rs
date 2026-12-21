use crate::disk::Disk;
use std::path::PathBuf;

pub(crate) fn remove_made_folders(disk: &dyn Disk, made: &[PathBuf]) {
    for folder in made.iter().rev() {
        let _ = disk.remove_dir(folder);
    }
}
