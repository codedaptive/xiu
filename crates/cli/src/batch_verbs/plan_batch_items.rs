use super::{files_error_answer, CheckedItem, CheckedKind, PlannedBatch};
use crate::answer::{file_answer, file_change_from_entry, Answer, FileChange};
use crate::args::Verb;
use edits::{plan_edit_file, LinesChanged, TingClient};
use files::{BatchItem, FilesError, TargetOp};
use std::path::{Path, PathBuf};

/// Pass 2 of a batch: plans every checked item in the repository `repo` on its file's current bytes, in order,
/// writing nothing. Each item's paths, the zone walls and the kept records were already checked in pass 1
/// (`check_item_paths`). Each item's path is checked first for what is at it, as the files form would check it
/// (`files::check_target` with `walls`: an `edit_file` as a write, following a final link; a move or delete source at
/// its own location), so a path under a file, or a folder at the path, is refused (exit 1) rather than failing its
/// read. A move or delete source with nothing at its path is stale (exit 4) when the item gives `expected_hash` and
/// refused as missing (exit 1) when it does not; that item answers for the batch, before any later item is planned.
/// Then an `edit_file` is planned by `edits::plan_edit_file` (its parse check through `ting` included; its refusal
/// names the item, `item <n>: `; through a symlink it reads the link's target), a move or delete against
/// `expected_hash` or, when that is absent, the file's current hash. A move or delete of a symlink moves or deletes
/// the link itself, so its hash is `files::link_hash` of the link's own target text and the target is never read (0
/// chars). A file or link that cannot be read is the batch's answer.
pub fn plan_batch_items(
    repo: &Path,
    walls: Option<&str>,
    checked: Vec<CheckedItem>,
    ting: &dyn TingClient,
) -> Result<PlannedBatch, Box<Answer>> {
    let mut planned = PlannedBatch::default();
    for (index, item) in checked.into_iter().enumerate() {
        plan_item(repo, walls, index, item, ting, &mut planned)?;
    }
    Ok(planned)
}

fn plan_item(
    repo: &Path,
    walls: Option<&str>,
    index: usize,
    item: CheckedItem,
    ting: &dyn TingClient,
    planned: &mut PlannedBatch,
) -> Result<(), Box<Answer>> {
    let disk = |error| Box::new(files_error_answer(Verb::Batch, error));
    let op = match item.kind {
        CheckedKind::EditFile(_) => TargetOp::Write,
        CheckedKind::Move { .. } | CheckedKind::Delete { .. } => TargetOp::Delete,
    };
    files::check_target(repo, walls, Path::new(&item.path), op)
        .map_err(|error| disk(missing_as_stale(error, &item.kind)))?;
    let link = match op {
        TargetOp::Delete => link_text(&item.target).map_err(disk)?,
        TargetOp::Write | TargetOp::Create => None,
    };
    let current = match link {
        Some(_) => None,
        None => files::read_current(&item.target).map_err(disk)?,
    };
    let old_hash = |expected: Option<&String>| {
        expected.cloned().or_else(|| link.as_deref().map(files::link_hash)).or_else(|| current.as_deref().map(files::hash_bytes))
    };
    let old_chars = current.as_deref().map_or(0, |bytes| {
        u64::try_from(String::from_utf8_lossy(bytes).chars().count()).unwrap_or(u64::MAX)
    });
    let path = item.path;
    match item.kind {
        CheckedKind::EditFile(request) => {
            let plan = plan_edit_file(repo, &path, request, current.as_deref(), ting).map_err(|refusal| {
                let reason = format!("item {index}: {}", refusal.reason);
                Box::new(file_answer(Verb::Batch, refusal.outcome.into(), Vec::new(), Some(reason)))
            })?;
            let old_hash = plan.entry.old_hash.clone();
            planned.items.push(BatchItem::Write { path: PathBuf::from(&path), old_hash, bytes: plan.bytes });
            planned.files.push(file_change_from_entry(plan.entry, plan.old_chars));
            planned.note = match (planned.note.take(), plan.note) {
                (Some(before), Some(note)) => Some(format!("{before}; {note}")),
                (before, note) => before.or(note),
            };
            planned.changed.push(path);
        }
        CheckedKind::Move { destination, expected_hash } => {
            let old_hash = old_hash(expected_hash);
            planned.items.push(BatchItem::Move {
                path: PathBuf::from(&path),
                destination: PathBuf::from(&destination),
                old_hash: old_hash.clone(),
            });
            planned.files.push(moved(path.clone(), old_hash.clone(), old_chars, None));
            planned.files.push(moved(destination.clone(), None, 0, old_hash));
            planned.changed.extend([path, destination]);
        }
        CheckedKind::Delete { expected_hash } => {
            let old_hash = old_hash(expected_hash);
            planned.items.push(BatchItem::Delete { path: PathBuf::from(&path), old_hash: old_hash.clone() });
            planned.files.push(moved(path.clone(), old_hash, old_chars, None));
            planned.changed.push(path);
        }
    }
    Ok(())
}

/// A move or delete source given `expected_hash` with nothing at its path is stale (exit 4), not missing: the file
/// the caller saw is gone. Every other error, and a missing path given no hash, is passed on.
fn missing_as_stale(error: FilesError, kind: &CheckedKind) -> FilesError {
    match (error, kind) {
        (
            FilesError::Missing { path },
            CheckedKind::Move { expected_hash: Some(hash), .. } | CheckedKind::Delete { expected_hash: Some(hash) },
        ) => FilesError::Stale { path, expected: Some((*hash).clone()), found: None },
        (error, _) => error,
    }
}

/// The target text of the symlink at `target`, or `None` when the entry is not a symlink (a regular file, or a
/// path that cannot be examined, which `read_current` then answers for).
fn link_text(target: &Path) -> Result<Option<PathBuf>, FilesError> {
    match std::fs::symlink_metadata(target) {
        Ok(meta) if meta.file_type().is_symlink() => std::fs::read_link(target)
            .map(Some)
            .map_err(|source| FilesError::Disk { path: target.to_path_buf(), action: "read", source }),
        _ => Ok(None),
    }
}

/// The file entry of a move's side or a delete: the content is not changed, so no lines and no line ending.
fn moved(path: String, old_hash: Option<String>, old_chars: u64, new_hash: Option<String>) -> FileChange {
    FileChange { path, old_hash, old_chars, new_hash, lines_changed: LinesChanged::default(), eol: None }
}
