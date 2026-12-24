use super::{CheckedItem, CheckedKind, PlannedBatch};
use crate::answer::{edit_refusal_answer, file_change_from_entry, files_error_answer, symbol_edit_refusal_answer, Answer, FileChange};
use crate::args::Verb;
use crate::kept::check_edit_target;
use edits::{plan_edit_file, LinesChanged};
use files::{BatchItem, FilesError, TargetOp};
use std::path::{Path, PathBuf};

pub fn plan_batch_items(
    disk: &dyn files::Disk,
    repo: &Path,
    walls: Option<&str>,
    kept: &[files::Kept],
    checked: Vec<CheckedItem>,
    ting: &dyn ting::Ting,
) -> Result<PlannedBatch, Box<Answer>> {
    let ctx = PlanContext { disk, repo, walls, kept, ting };
    let mut planned = PlannedBatch::default();
    for (index, item) in checked.into_iter().enumerate() {
        plan_item(&ctx, index, item, &mut planned)?;
    }
    Ok(planned)
}

struct PlanContext<'a> {
    disk: &'a dyn files::Disk,
    repo: &'a Path,
    walls: Option<&'a str>,
    kept: &'a [files::Kept],
    ting: &'a dyn ting::Ting,
}

fn plan_item(
    ctx: &PlanContext,
    index: usize,
    item: CheckedItem,
    planned: &mut PlannedBatch,
) -> Result<(), Box<Answer>> {
    let PlanContext { disk, repo, walls, kept, ting } = *ctx;
    let disk_error = |error| Box::new(files_error_answer(Verb::Batch, error));
    let named = |mut answer: Box<Answer>| {
        answer.reason = answer.reason.take().map(|reason| format!("item {index}: {reason}"));
        answer
    };
    let refused = |refusal| named(Box::new(edit_refusal_answer(Verb::Batch, refusal)));
    let path = item.path;
    let plan = match item.kind {
        CheckedKind::Edit(request) => {
            let resolved = edits::resolve_edit_symbol(repo, request, ting).map_err(|refusal| {
                named(Box::new(symbol_edit_refusal_answer(Verb::Batch, &request.symbol, refusal)))
            })?;
            check_edit_target(disk, Verb::Batch, repo, walls, kept, resolved.path()).map_err(named)?;
            edits::plan_resolved_edit_symbol_on(disk, repo, walls, request, &resolved, ting)
                .map_err(refused)?
        }
        CheckedKind::EditFile(request) => {
            files::check_target_on(disk, repo, walls, Path::new(&path), TargetOp::Write).map_err(disk_error)?;
            let current = files::read_current_at_on(disk, repo, Path::new(&path)).map_err(disk_error)?;
            plan_edit_file(repo, &path, request, current.as_deref(), ting)
                .map_err(|refusal| refused(refusal.into()))?
        }
        CheckedKind::Move { expected_hash, .. } | CheckedKind::Delete { expected_hash } => {
            files::check_target_on(disk, repo, walls, Path::new(&path), TargetOp::Delete)
                .map_err(|error| disk_error(missing_as_stale(error, &item.kind)))?;
            let destination = match item.kind {
                CheckedKind::Move { destination, .. } => Some(destination),
                _ => None,
            };
            return plan_move_or_delete(disk, repo, path, &item.target, destination, expected_hash, planned);
        }
    };
    let path = plan.entry.path.clone();
    let old_hash = plan.entry.old_hash.clone();
    planned.items.push(BatchItem::Write { path: PathBuf::from(&path), old_hash, bytes: plan.bytes });
    planned.files.push(file_change_from_entry(plan.entry, plan.old_chars));
    planned.note = edits::join_notes(planned.note.take().into_iter().chain(plan.note));
    planned.changed.push(path);
    Ok(())
}

fn plan_move_or_delete(
    disk: &dyn files::Disk,
    repo: &Path,
    path: String,
    target: &Path,
    destination: Option<String>,
    expected_hash: Option<&String>,
    planned: &mut PlannedBatch,
) -> Result<(), Box<Answer>> {
    let disk_error = |error| Box::new(files_error_answer(Verb::Batch, error));
    let link = files::link_text_on(disk, target, Path::new(&path)).map_err(disk_error)?;
    let current = match link {
        Some(_) => None,
        None => files::read_current_at_on(disk, repo, Path::new(&path)).map_err(disk_error)?,
    };
    let old_hash = expected_hash.cloned()
        .or_else(|| link.as_deref().map(files::link_hash))
        .or_else(|| current.as_deref().map(files::hash_bytes));
    let old_chars = edits::char_count(current.as_deref());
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

fn moved(path: String, old_hash: Option<String>, old_chars: u64, new_hash: Option<String>) -> FileChange {
    FileChange { path, old_hash, old_chars, new_hash, lines_changed: LinesChanged::default(), eol: None }
}
