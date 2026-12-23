use super::kept_overlap::overlap_at;
use std::path::{Component, Path, PathBuf};

pub(super) fn kept_overlap_resolved<'a>(
    disk: &dyn files::Disk,
    repo: &Path,
    path: &str,
    kept: &'a [files::Kept],
) -> Option<(&'a files::Kept, String)> {
    let relative = files::normalise_repo_path(path)
        .ok()
        .or_else(|| resolve_inner_parent(disk, repo, Path::new(path)))?;
    overlap_at(disk, repo, &[(path, relative)], kept)
}

fn resolve_inner_parent(disk: &dyn files::Disk, repo: &Path, path: &Path) -> Option<PathBuf> {
    let mut parts = path.components();
    if !matches!(parts.next(), Some(Component::Normal(_))) || !parts.any(|part| part == Component::ParentDir) {
        return None;
    }
    let location = files::resolve_path_on(disk, repo, None, path, false).ok()?;
    let relative = location.strip_prefix(disk.canonicalize(repo).ok()?).ok()?;
    (!relative.as_os_str().is_empty()).then(|| relative.to_owned())
}
