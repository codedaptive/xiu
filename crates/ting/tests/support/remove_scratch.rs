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
#[cfg(windows)]
#[path = "remove_scratch/rename_aside.rs"]
mod rename_aside;
#[cfg(windows)]
#[path = "remove_scratch/tasklist_alive.rs"]
mod tasklist_alive;

use check_contained::check_contained;
#[cfg(unix)]
use check_handles::check_handles;
use check_writer::check_writer;
#[cfg(windows)]
use rename_aside::rename_aside;

pub fn remove_scratch(root: &Path, created: &Path, path: &Path) -> Result<(), String> {
    check_contained(root, created, path)?;
    check_writer(path)?;
    #[cfg(unix)]
    {
        check_handles(path)?;
        fs::remove_dir_all(path).map_err(|e| format!("remove {}: {e}", path.display()))
    }
    #[cfg(windows)]
    {
        let aside = rename_aside(root, path)?;
        fs::remove_dir_all(&aside)
            .map_err(|e| format!("remove {0}: {e}; folder kept: {0}", aside.display()))
    }
}
