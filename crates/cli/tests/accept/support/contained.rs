use std::fs;
use std::path::Path;

pub fn contained(base: &Path, home: &Path, prefix: &str) -> Result<(), String> {
    real_dir(base)?;
    let resolved = fs::canonicalize(base).map_err(|e| format!("canonicalize {}: {e}", base.display()))?;
    if resolved != base {
        return Err(format!("the folder resolves to {}", resolved.display()));
    }
    let temp = fs::canonicalize(std::env::temp_dir()).map_err(|e| format!("canonicalize the temp folder: {e}"))?;
    let named = base.file_name().and_then(|name| name.to_str()).is_some_and(|name| name.starts_with(prefix));
    if !named || base.parent() != Some(temp.as_path()) {
        return Err(format!("not a {prefix} folder directly inside {}", temp.display()));
    }
    if home.parent() != Some(base) {
        return Err(format!("home {} is not directly inside the folder", home.display()));
    }
    real_dir(home)
}

fn real_dir(path: &Path) -> Result<(), String> {
    let meta = fs::symlink_metadata(path).map_err(|e| format!("read {}: {e}", path.display()))?;
    meta.is_dir().then_some(()).ok_or_else(|| format!("{} is not a real folder", path.display()))
}
