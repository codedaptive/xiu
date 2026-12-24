use std::path::{Component, Path};

pub fn check_scratch(root: &Path, path: &Path) -> Result<(), String> {
    let relative = path.strip_prefix(root)
        .map_err(|_| format!("{} is outside scratch {}", path.display(), root.display()))?;
    if relative.components().any(|part| !matches!(part, Component::Normal(_))) {
        return Err(format!("{} is not a plain scratch path", path.display()));
    }
    if root.canonicalize().map_err(|error| error.to_string())? != root {
        return Err(format!("{} is not the original scratch path", root.display()));
    }
    plain_tree(root).map_err(|error| format!("{}: {error}", root.display()))
}

fn plain_tree(path: &Path) -> std::io::Result<()> {
    let metadata = std::fs::symlink_metadata(path)?;
    if metadata.file_type().is_symlink() {
        return Err(std::io::Error::other(format!("refusing linked scratch path {}", path.display())));
    }
    if metadata.is_dir() {
        for entry in std::fs::read_dir(path)? {
            plain_tree(&entry?.path())?;
        }
    }
    Ok(())
}
