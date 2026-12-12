use super::{CheckedItem, CheckedKind, PlannedBatch};
use crate::answer::{
    edit_refusal_answer, file_answer, file_change_from_entry, files_error_answer, Answer, FileChange,
};
use crate::args::Verb;
use crate::kept::check_edit_target;
use edits::{plan_edit_file, LinesChanged, TingClient};
use files::{BatchItem, FilesError, TargetOp};
use std::path::{Path, PathBuf};

pub fn plan_batch_items(
    repo: &Path,
    walls: Option<&str>,
    kept: &[files::Kept],
    checked: Vec<CheckedItem>,
    ting: &dyn TingClient,
) -> Result<PlannedBatch, Box<Answer>> {
    let mut planned = PlannedBatch::default();
    for (index, item) in checked.into_iter().enumerate() {
        plan_item(repo, walls, kept, index, item, ting, &mut planned)?;
    }
    Ok(planned)
}

fn plan_item(
    repo: &Path,
    walls: Option<&str>,
    kept: &[files::Kept],
    index: usize,
    item: CheckedItem,
    ting: &dyn TingClient,
    planned: &mut PlannedBatch,
) -> Result<(), Box<Answer>> {
    let disk = |error| Box::new(files_error_answer(Verb::Batch, error));
    let path = item.path;
    let plan = match item.kind {
        CheckedKind::Edit(request) => {
            let named = |mut answer: Box<Answer>| {
                answer.reason = answer.reason.take().map(|reason| format!("item {index}: {reason}"));
                answer
            };
            let refused = |refusal| named(Box::new(edit_refusal_answer(Verb::Batch, refusal)));
            let resolved = edits::resolve_edit_symbol(repo, request, ting).map_err(refused)?;
            check_edit_target(Verb::Batch, repo, walls, kept, resolved.path()).map_err(named)?;
            edits::plan_resolved_edit_symbol(repo, walls, request, &resolved, ting).map_err(refused)?
        }
        CheckedKind::EditFile(request) => {
            files::check_target(repo, walls, Path::new(&path), TargetOp::Write).map_err(disk)?;
            let current = files::read_current_at(repo, Path::new(&path)).map_err(disk)?;
            plan_edit_file(repo, &path, request, current.as_deref(), ting).map_err(|refusal| {
                let reason = format!("item {index}: {}", refusal.reason);
                Box::new(file_answer(Verb::Batch, refusal.outcome.into(), Vec::new(), Some(reason)))
            })?
        }
        CheckedKind::Move { expected_hash, .. } | CheckedKind::Delete { expected_hash } => {
            files::check_target(repo, walls, Path::new(&path), TargetOp::Delete)
                .map_err(|error| disk(missing_as_stale(error, &item.kind)))?;
            let destination = match item.kind {
                CheckedKind::Move { destination, .. } => Some(destination),
                _ => None,
            };
            return plan_move_or_delete(repo, path, &item.target, destination, expected_hash, planned);
        }
    };
    let path = plan.entry.path.clone();
    let old_hash = plan.entry.old_hash.clone();
    planned.items.push(BatchItem::Write { path: PathBuf::from(&path), old_hash, bytes: plan.bytes });
    planned.files.push(file_change_from_entry(plan.entry, plan.old_chars));
    planned.note = match (planned.note.take(), plan.note) {
        (Some(before), Some(note)) => Some(format!("{before}; {note}")),
        (before, note) => before.or(note),
    };
    planned.changed.push(path);
    Ok(())
}

fn plan_move_or_delete(
    repo: &Path,
    path: String,
    target: &Path,
    destination: Option<String>,
    expected_hash: Option<&String>,
    planned: &mut PlannedBatch,
) -> Result<(), Box<Answer>> {
    let disk = |error| Box::new(files_error_answer(Verb::Batch, error));
    let link = link_text(target, &path).map_err(disk)?;
    let current = match link {
        Some(_) => None,
        None => files::read_current_at(repo, Path::new(&path)).map_err(disk)?,
    };
    let old_hash = expected_hash.cloned()
        .or_else(|| link.as_deref().map(files::link_hash))
        .or_else(|| current.as_deref().map(files::hash_bytes));
    let old_chars = current.as_deref().map_or(0, |bytes| {
        u64::try_from(String::from_utf8_lossy(bytes).chars().count()).unwrap_or(u64::MAX)
    });
    match destination {
        Some(destination) => {
            planned.items.push(BatchItem::Move {
                path: PathBuf::from(&path),
                destination: PathBuf::from(&destination),
                old_hash: old_hash.clone(),
            });
            planned.files.push(moved(path.clone(), old_hash.clone(), old_chars, None));
            planned.files.push(moved(destination.clone(), None, 0, old_hash));
            planned.changed.extend([path, destination]);
        }
        None => {
            planned.items.push(BatchItem::Delete { path: PathBuf::from(&path), old_hash: old_hash.clone() });
            planned.files.push(moved(path.clone(), old_hash, old_chars, None));
            planned.changed.push(path);
        }
    }
    Ok(())
}

fn missing_as_stale(error: FilesError, kind: &CheckedKind) -> FilesError {
    match (error, kind) {
        (
            FilesError::Missing { path },
            CheckedKind::Move { expected_hash: Some(hash), .. } | CheckedKind::Delete { expected_hash: Some(hash) },
        ) => FilesError::Stale { path, expected: Some((*hash).clone()), found: None },
        (error, _) => error,
    }
}

fn link_text(target: &Path, path: &str) -> Result<Option<PathBuf>, FilesError> {
    match std::fs::symlink_metadata(target) {
        Ok(meta) if meta.file_type().is_symlink() => std::fs::read_link(target)
            .map(Some)
            .map_err(|source| FilesError::Disk { path: PathBuf::from(path), action: "read", source }),
        _ => Ok(None),
    }
}

fn moved(path: String, old_hash: Option<String>, old_chars: u64, new_hash: Option<String>) -> FileChange {
    FileChange { path, old_hash, old_chars, new_hash, lines_changed: LinesChanged::default(), eol: None }
}
