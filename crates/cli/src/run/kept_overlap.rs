use crate::file_verbs::normalise_repo_path;
use std::path::{Path, PathBuf};

/// The first record in `kept` that one of the command's `paths` (as given, relative to the repository `repo`)
/// overlaps, with that path. Two paths overlap when a location of one is, or is a folder holding, a location of the
/// other. A path's locations are what `files::resolve_path` answers for it with and without following a link at the
/// path, so a path through a link and the link itself meet where they point. A form `resolve_path` refuses (a path
/// under a dangling symlink, a dangling link when followed, or a link whose target lies outside the root when
/// followed) gives no location. Walls are not passed:
/// a kept record's paths lie outside the walls, so walls would refuse every one. A call path `normalise_repo_path`
/// refuses is skipped: the command's own refusal answers it. A repository that cannot be canonicalised overlaps
/// nothing, and the command answers it.
pub fn kept_overlap<'a>(
    repo: &Path,
    paths: &[String],
    kept: &'a [files::Kept],
) -> Option<(&'a files::Kept, String)> {
    let root = repo.canonicalize().ok()?;
    let calls: Vec<(&String, Vec<PathBuf>)> = paths
        .iter()
        .filter_map(|path| normalise_repo_path(path).ok().map(|relative| (path, locations(&root, &relative))))
        .collect();
    kept.iter().find_map(|record| {
        let held: Vec<PathBuf> = record.paths.iter().flat_map(|path| locations(&root, path)).collect();
        calls
            .iter()
            .find(|(_, places)| places.iter().any(|place| held.iter().any(|other| nested(place, other))))
            .map(|(path, _)| (record, path.to_string()))
    })
}

fn nested(one: &Path, other: &Path) -> bool {
    one.starts_with(other) || other.starts_with(one)
}

fn locations(root: &Path, path: &Path) -> Vec<PathBuf> {
    [false, true].into_iter().filter_map(|follow| files::resolve_path(root, None, path, follow).ok()).collect()
}
