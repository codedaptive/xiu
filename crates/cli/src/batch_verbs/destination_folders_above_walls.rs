use files::FilesError;
use std::fs;
use std::io::ErrorKind;
use std::path::{Component, Path, PathBuf};

/// The folders a `move_file` to `destination` (normalised, relative to `repo`) would make, checked against the zone
/// `walls` in a batch's first pass, since every folder a move makes must lie inside the walls (SPEC-xiu-surface,
/// "Paths, links and folders", Folders; the pass-1 placement is in "Writing"). Walks up from the destination's parent
/// without following links until it meets a folder, and checks the shallowest missing one, as the files crate's own
/// write-time check does: every deeper one lies under it.
/// Refused "`destination`: outside the zone walls: <folder>", the files crate's text. A repository that cannot be
/// canonicalised fails `files::resolve_path` first, which answers as a disk error (`failed`, exit 5) in pass 1. Any
/// other case (a parent that is a file or a link, a parent that cannot be read) passes here, so pass 2 answers it in
/// item order; the files crate still guards every write.
/// This file has no sibling test file: it only touches the file system, and the `batch_destination_folders_*` rows in
/// `tests/surface/batch.rs` prove it.
pub fn destination_folders_above_walls(repo: &Path, walls: Option<&str>, destination: &str) -> Result<(), FilesError> {
    if walls.is_none() {
        return Ok(());
    }
    let location = files::resolve_path(repo, walls, Path::new(destination), false)?;
    let Some(shallowest) = shallowest_missing(&location) else {
        return Ok(());
    };
    let Ok(canonical_repo) = fs::canonicalize(repo) else {
        return Ok(());
    };
    let Ok(relative) = shallowest.strip_prefix(&canonical_repo) else {
        return Ok(());
    };
    let names: Vec<_> = relative
        .components()
        .filter_map(|part| match part {
            Component::Normal(name) => Some(name.to_string_lossy()),
            _ => None,
        })
        .collect();
    match files::check_walls(walls, &[names.join("/")]) {
        Err(FilesError::Refused { reason, .. }) => Err(FilesError::Refused { path: PathBuf::from(destination), reason }),
        _ => Ok(()),
    }
}

/// The shallowest missing parent of `location`, or None when none is missing or the walk meets anything but a
/// missing entry or a folder.
fn shallowest_missing(location: &Path) -> Option<&Path> {
    let mut shallowest = None;
    for ancestor in location.ancestors().skip(1) {
        match fs::symlink_metadata(ancestor) {
            Ok(metadata) if metadata.is_dir() => return shallowest,
            Err(error) if matches!(error.kind(), ErrorKind::NotFound | ErrorKind::NotADirectory) => {
                shallowest = Some(ancestor);
            }
            _ => return None,
        }
    }
    None
}
