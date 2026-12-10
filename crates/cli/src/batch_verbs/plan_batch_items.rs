use super::{files_error_answer, resolve_destination, BatchItemRequest, PlanStop, PlannedBatch};
use crate::answer::{file_answer, file_change_from_entry, ting_unavailable, Answer, FileChange, Outcome};
use crate::args::{UsageError, Verb};
use crate::file_verbs::resolve_repo_path;
use edits::{plan_edit_file, EditFileRequest, LinesChanged, TingClient};
use files::BatchItem;
use std::path::{Path, PathBuf};
use ting::Part;

/// An item whose paths passed the checks: its relative path, the absolute target to read, and what it does.
struct Checked<'a> {
    path: String,
    target: PathBuf,
    kind: Kind<'a>,
}

enum Kind<'a> {
    EditFile(&'a EditFileRequest),
    Move { destination: String, expected_hash: Option<&'a String> },
    Delete { expected_hash: Option<&'a String> },
}

/// Works out every item of a batch in the repository `repo`, writing nothing. First every item is checked before
/// anything is read: an `edit` item answers unavailable while `ting` does not answer part A and is a usage error
/// when it does (not in this build yet); a source path goes through `resolve_repo_path` and a move's destination
/// through `resolve_destination`, and a refusal names the item (`item <n>: `, 0-based). Then each item is planned
/// on its file's current bytes: an `edit_file` by `edits::plan_edit_file` (its refusal names the item), a move or
/// delete against `expected_hash` or, when that is absent, the file's current hash.
pub fn plan_batch_items(
    repo: &Path,
    requests: &[BatchItemRequest],
    ting: &dyn TingClient,
) -> Result<PlannedBatch, PlanStop> {
    let checked = requests
        .iter()
        .enumerate()
        .map(|(index, request)| check_item(repo, index, request, ting))
        .collect::<Result<Vec<_>, _>>()?;
    let mut planned = PlannedBatch::default();
    for (index, item) in checked.into_iter().enumerate() {
        plan_item(repo, index, item, ting, &mut planned)?;
    }
    Ok(planned)
}

fn check_item<'a>(
    repo: &Path,
    index: usize,
    request: &'a BatchItemRequest,
    ting: &dyn TingClient,
) -> Result<Checked<'a>, PlanStop> {
    let refuse = |reason: String| PlanStop::Answer(Box::new(refused(index, reason)));
    let (path, kind) = match request {
        BatchItemRequest::Edit if !ting.answers(Part::A) => {
            return Err(PlanStop::Answer(Box::new(ting_unavailable(Verb::Batch))));
        }
        BatchItemRequest::Edit => {
            let message = "`edit` items in a batch are not in this build yet".to_string();
            return Err(PlanStop::Usage(UsageError { message }));
        }
        BatchItemRequest::EditFile(request) => (&request.path, Kind::EditFile(request)),
        BatchItemRequest::MoveFile { path, destination, expected_hash } => {
            let destination = resolve_destination(repo, destination).map_err(refuse)?;
            (path, Kind::Move { destination, expected_hash: expected_hash.as_ref() })
        }
        BatchItemRequest::DeleteFile { path, expected_hash } => {
            (path, Kind::Delete { expected_hash: expected_hash.as_ref() })
        }
    };
    let (path, target) = resolve_repo_path(repo, path).map_err(refuse)?;
    Ok(Checked { path, target, kind })
}

fn plan_item(
    repo: &Path,
    index: usize,
    item: Checked,
    ting: &dyn TingClient,
    planned: &mut PlannedBatch,
) -> Result<(), PlanStop> {
    let stop = |answer| PlanStop::Answer(Box::new(answer));
    let current =
        files::read_current(&item.target).map_err(|error| stop(files_error_answer(Verb::Batch, repo, error)))?;
    let old_hash = |expected: Option<&String>| expected.cloned().or_else(|| current.as_deref().map(files::hash_bytes));
    let old_chars = current.as_deref().map_or(0, |bytes| {
        u64::try_from(String::from_utf8_lossy(bytes).chars().count()).unwrap_or(u64::MAX)
    });
    let path = item.path;
    match item.kind {
        Kind::EditFile(request) => {
            let plan = plan_edit_file(repo, &path, request, current.as_deref(), ting).map_err(|refusal| {
                let reason = format!("item {index}: {}", refusal.reason);
                stop(file_answer(Verb::Batch, refusal.outcome.into(), Vec::new(), Some(reason)))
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
        Kind::Move { destination, expected_hash } => {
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
        Kind::Delete { expected_hash } => {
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

fn refused(index: usize, reason: String) -> Answer {
    file_answer(Verb::Batch, Outcome::Refused, Vec::new(), Some(format!("item {index}: {reason}")))
}
