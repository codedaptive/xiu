use std::fs;
use std::path::{Path, PathBuf};

pub fn rename_aside(root: &Path, path: &Path) -> Result<PathBuf, String> {
    let mut name = path.file_name().unwrap_or_default().to_os_string();
    name.push(".removing");
    let aside = root.join(name);
    if fs::symlink_metadata(&aside).is_ok() {
        return Err(format!("{} already exists; folder kept: {}", aside.display(), path.display()));
    }
    fs::rename(path, &aside).map_err(|e| {
        format!("rename {0} aside refused (an open handle under it?): {e}; folder kept: {0}", path.display())
    })?;
    Ok(aside)
}
