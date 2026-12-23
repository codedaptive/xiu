use files::{normalise_repo_path, KeptOp, KeptSide};
use std::path::{Path, PathBuf};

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

pub(super) fn overlap_at<'a>(
    disk: &dyn files::Disk,
    repo: &Path,
    named: &[(&str, PathBuf)],
    kept: &'a [files::Kept],
) -> Option<(&'a files::Kept, String)> {
    let root = disk.canonicalize(repo).ok()?;
    let calls: Vec<_> = named
        .iter()
        .map(|(path, relative)| (*path, forms(disk, &root, relative, &[false, true])))
        .collect();
    kept.iter().find_map(|record| {
        let held: Vec<Forms> = record.sides.iter().map(|side| side_forms(disk, &root, side)).collect();
        calls
            .iter()
            .find(|(_, call)| held.iter().any(|other| overlaps(call, other)))
            .map(|(path, _)| (record, path.to_string()))
    })
}

struct Forms {
    plain: PathBuf,
    resolved: Vec<PathBuf>,
}

fn side_forms(disk: &dyn files::Disk, root: &Path, side: &KeptSide) -> Forms {
    let own_location = side.link && matches!(side.op, KeptOp::Delete | KeptOp::MoveSource | KeptOp::MoveDestination);
    let follows: &[bool] = if own_location { &[false] } else { &[false, true] };
    forms(disk, root, &side.path, follows)
}

fn forms(disk: &dyn files::Disk, root: &Path, path: &Path, follows: &[bool]) -> Forms {
    Forms {
        plain: root.join(path),
        resolved: follows
            .iter()
            .filter_map(|&follow| files::resolve_path_on(disk, root, None, path, follow).ok())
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
