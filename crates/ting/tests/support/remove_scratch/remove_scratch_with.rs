use super::check_contained::check_contained;
#[cfg(unix)]
use super::check_handles::check_handles;
use super::check_writer::check_writer;
#[cfg(windows)]
use super::rename_aside::rename_aside;
use std::io;
use std::path::Path;

pub fn remove_scratch_with(
    root: &Path,
    created: &Path,
    path: &Path,
    delete: fn(&Path) -> io::Result<()>,
) -> Result<(), String> {
    check_contained(root, created, path)?;
    check_writer(path)?;
    #[cfg(unix)]
    {
        check_handles(path)?;
        delete(path).map_err(|e| format!("remove {}: {e}", path.display()))
    }
    #[cfg(windows)]
    {
        let aside = rename_aside(root, path)?;
        delete(&aside).map_err(|e| format!("remove {0}: {e}; folder kept: {0}", aside.display()))
    }
}
