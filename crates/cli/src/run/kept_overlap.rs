use crate::file_verbs::normalise_repo_path;
use std::path::{Path, PathBuf};

/// The first record in `kept` that one of the command's `paths` (as given, relative to the repository `repo`)
/// overlaps, with that path. Two paths overlap when they are equal, or one is a folder that holds the other. Each
/// path is compared in two ways: its plain form, the canonical root joined with the path, always; and the places
/// `files::resolve_path` gives for it with and without following a link at the path, where it gives any, so a path
/// through a link and the link itself meet where they point. Plain is compared with plain and resolved with resolved,
/// and either pair overlapping counts: a path `resolve_path` refuses still overlaps by its plain form. Walls are not
/// passed: a kept record's paths lie outside the walls, so walls would refuse every one. A call path
/// `normalise_repo_path` refuses is skipped: the command's own refusal answers it. A repository that cannot be
/// canonicalised overlaps nothing, and the command answers it.
pub fn kept_overlap<'a>(
    repo: &Path,
    paths: &[String],
    kept: &'a [files::Kept],
) -> Option<(&'a files::Kept, String)> {
    let root = repo.canonicalize().ok()?;
    let calls: Vec<(&String, Forms)> = paths
        .iter()
        .filter_map(|path| normalise_repo_path(path).ok().map(|relative| (path, forms(&root, &relative))))
        .collect();
    kept.iter().find_map(|record| {
        let held: Vec<Forms> = record.paths.iter().map(|path| forms(&root, path)).collect();
        calls
            .iter()
            .find(|(_, call)| held.iter().any(|other| overlaps(call, other)))
            .map(|(path, _)| (record, path.to_string()))
    })
}

/// A path's plain form and the forms `files::resolve_path` gives for it.
struct Forms {
    plain: PathBuf,
    resolved: Vec<PathBuf>,
}

fn forms(root: &Path, path: &Path) -> Forms {
    Forms {
        plain: root.join(path),
        resolved: [false, true]
            .into_iter()
            .filter_map(|follow| files::resolve_path(root, None, path, follow).ok())
            .collect(),
    }
}

fn overlaps(one: &Forms, other: &Forms) -> bool {
    nested(&one.plain, &other.plain)
        || one.resolved.iter().any(|place| other.resolved.iter().any(|held| nested(place, held)))
}

fn nested(one: &Path, other: &Path) -> bool {
    one.starts_with(other) || other.starts_with(one)
}
