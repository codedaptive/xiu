use std::fs;
use std::path::Path;

#[path = "remove_scratch/check_contained.rs"]
mod check_contained;
#[cfg(unix)]
#[path = "remove_scratch/check_handles.rs"]
mod check_handles;
#[path = "remove_scratch/check_writer.rs"]
mod check_writer;
#[path = "remove_scratch/is_alive.rs"]
mod is_alive;
#[cfg(windows)]
#[path = "remove_scratch/pid_listed.rs"]
mod pid_listed;
#[path = "remove_scratch/remove_scratch_with.rs"]
mod remove_scratch_with;
#[cfg(windows)]
#[path = "remove_scratch/rename_aside.rs"]
mod rename_aside;
#[cfg(windows)]
#[path = "remove_scratch/tasklist_alive.rs"]
mod tasklist_alive;

pub use remove_scratch_with::remove_scratch_with;

pub fn remove_scratch(root: &Path, created: &Path, path: &Path) -> Result<(), String> {
    remove_scratch_with(root, created, path, |folder| fs::remove_dir_all(folder))
}
