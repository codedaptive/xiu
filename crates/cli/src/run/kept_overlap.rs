use crate::file_verbs::normalise_repo_path;
use std::path::{Path, PathBuf};

/// The first record in `kept` that one of the command's `paths` (as given, relative to the repository `repo`)
/// overlaps, with that path. Two paths overlap when a location of one is, or is a folder holding, a location of the
/// other. A path's locations are where it lands once its parent folder is resolved on disk (the nearest folder that
/// exists, canonicalised, with the rest appended), and, when that is a symbolic link that resolves, the link's
/// target too, so a path through a link and the link itself meet where they point. A call path
/// `normalise_repo_path` refuses is skipped: the command's own refusal answers it. A repository that cannot be
/// canonicalised overlaps nothing, and the command answers it.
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

fn locations(root: &Path, relative: &Path) -> Vec<PathBuf> {
    let joined = root.join(relative);
    let own = match (joined.parent(), joined.file_name()) {
        (Some(parent), Some(name)) => resolved(parent).join(name),
        _ => joined,
    };
    let target = own.symlink_metadata().is_ok_and(|meta| meta.is_symlink()).then(|| own.canonicalize().ok());
    std::iter::once(own.clone()).chain(target.flatten()).collect()
}

/// `folder` with its nearest existing ancestor canonicalised and the parts below it appended as they are.
fn resolved(folder: &Path) -> PathBuf {
    let mut rest = Vec::new();
    let mut current = folder;
    loop {
        if let Ok(mut real) = current.canonicalize() {
            real.extend(rest.iter().rev());
            return real;
        }
        let (Some(parent), Some(name)) = (current.parent(), current.file_name()) else {
            return folder.to_path_buf();
        };
        rest.push(name);
        current = parent;
    }
}
