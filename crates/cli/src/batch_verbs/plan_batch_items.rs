use super::{files_error_answer, CheckedItem, CheckedKind, PlannedBatch};
use crate::answer::{file_answer, file_change_from_entry, Answer, FileChange};
use crate::args::Verb;
use edits::{plan_edit_file, LinesChanged, TingClient};
use files::BatchItem;
use std::path::{Path, PathBuf};

/// Plans every checked item of a batch in the repository `repo` on its file's current bytes, in order, writing
/// nothing: an `edit_file` by `edits::plan_edit_file` (its parse check through `ting` included; its refusal names
/// the item, `item <n>: `), a move or delete against `expected_hash` or, when that is absent, the file's current
/// hash. A file that cannot be read is the batch's answer.
pub fn plan_batch_items(
    repo: &Path,
    checked: Vec<CheckedItem>,
    ting: &dyn TingClient,
) -> Result<PlannedBatch, Box<Answer>> {
    let mut planned = PlannedBatch::default();
    for (index, item) in checked.into_iter().enumerate() {
        plan_item(repo, index, item, ting, &mut planned)?;
    }
    Ok(planned)
}

fn plan_item(
    repo: &Path,
    index: usize,
    item: CheckedItem,
    ting: &dyn TingClient,
    planned: &mut PlannedBatch,
) -> Result<(), Box<Answer>> {
    let current = files::read_current(&item.target).map_err(|error| Box::new(files_error_answer(Verb::Batch, error)))?;
    let old_hash = |expected: Option<&String>| expected.cloned().or_else(|| current.as_deref().map(files::hash_bytes));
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

/// The file entry of a move's side or a delete: the content is not changed, so no lines and no line ending.
fn moved(path: String, old_hash: Option<String>, old_chars: u64, new_hash: Option<String>) -> FileChange {
    FileChange { path, old_hash, old_chars, new_hash, lines_changed: LinesChanged::default(), eol: None }
}
