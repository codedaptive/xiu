use super::overlap_at::overlap_at;
use files::normalise_repo_path;
use std::path::Path;

pub fn kept_overlap<'a>(
    disk: &dyn files::Disk,
    repo: &Path,
    paths: &[String],
    kept: &'a [files::Kept],
) -> Option<(&'a files::Kept, String)> {
    let named: Vec<_> = paths
        .iter()
        .filter_map(|path| Some((path.as_str(), normalise_repo_path(path).ok()?)))
        .collect();
    overlap_at(disk, repo, &named, kept)
}
