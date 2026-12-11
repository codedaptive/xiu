use super::{BatchItemRequest, CheckedItem, CheckedKind};
use crate::answer::{file_answer, files_error_answer, ting_unavailable, Answer, Outcome};
use crate::args::Verb;
use crate::file_verbs::{normalise_repo_path, resolve_repo_parent, resolve_repo_path, slashed_path};
use crate::kept::{kept_overlap, kept_refusal};
use edits::TingClient;
use std::path::{Path, PathBuf};
use ting::Part;

/// Pass 1 of a batch in the repository `repo`: every item's paths checked in item order, before any item is planned
/// or any batch record is read. For each item: its path against the root (an `edit_file` path through
/// `resolve_repo_path`; a move's source and a delete's path through `resolve_repo_parent`, since the files crate moves
/// or deletes a link at the path as itself, never its target), then against the zone `walls` (`files::resolve_path`,
/// following a final link for an `edit_file` only; it only stats), then against the `kept` records recovery left
/// whole (`kept_overlap`, refused by `kept_refusal`). For a move, its destination is then normalised by text
/// (`normalise_repo_path`, no link followed), checked against the root and the walls without following a link at it
/// (`files::resolve_path`: a dangling folder link above it is judged by its text, and a destination leading out is
/// answered "`<dest>` leads out of the repository."), against the kept records, and then the shallowest folder the
/// move would make against the walls (`files::check_new_folders`). A link at the destination is answered in pass 2
/// as already existing, a parent that is a file is answered in pass 2, and a parent that cannot be read is a disk
/// error (`failed`, exit 5) here. A source whose missing folder would sit inside the repository
/// passes, so pass 2 (`plan_batch_items`) answers it in item order: stale given an `expected_hash`, missing without
/// one. `edit` items name no paths and are skipped; once every item has passed, the first one is refused as not in
/// this build yet while `ting` answers part A, and answers unavailable while it does not. The first refusal is the
/// batch's answer, its reason naming the item (`item <n>: `, 0-based).
pub fn check_item_paths<'a>(
    repo: &Path,
    walls: Option<&str>,
    kept: &[files::Kept],
    requests: &'a [BatchItemRequest],
    ting: &dyn TingClient,
) -> Result<Vec<CheckedItem<'a>>, Box<Answer>> {
    let mut checked = Vec::new();
    let mut first_edit = None;
    for (index, request) in requests.iter().enumerate() {
        let named = |mut answer: Box<Answer>| {
            answer.reason = answer.reason.take().map(|reason| format!("item {index}: {reason}"));
            answer
        };
        match check_item(repo, walls, kept, request).map_err(named)? {
            Some(item) => checked.push(item),
            None => {
                first_edit.get_or_insert(index);
            }
        }
    }
    match first_edit {
        None => Ok(checked),
        Some(index) if ting.answers(Part::A) => {
            let reason = format!("item {index}: `edit` items in a batch are not in this build yet");
            Err(Box::new(file_answer(Verb::Batch, Outcome::Refused, Vec::new(), Some(reason))))
        }
        Some(_) => Err(Box::new(ting_unavailable(Verb::Batch))),
    }
}

/// One item's paths checked, or None for an `edit` item; a refusal's reason does not name the item yet.
fn check_item<'a>(
    repo: &Path,
    walls: Option<&str>,
    kept: &[files::Kept],
    request: &'a BatchItemRequest,
) -> Result<Option<CheckedItem<'a>>, Box<Answer>> {
    let refuse = |reason: String| Box::new(file_answer(Verb::Batch, Outcome::Refused, Vec::new(), Some(reason)));
    let source = |given: &str, resolved: Result<(String, PathBuf), String>, follow: bool| {
        let (relative, target) = resolved.map_err(refuse)?;
        check_side(repo, walls, kept, given, &relative, follow)?;
        Ok::<_, Box<Answer>>((relative, target))
    };
    let ((path, target), kind) = match request {
        BatchItemRequest::Edit => return Ok(None),
        BatchItemRequest::EditFile(request) => {
            (source(&request.path, resolve_repo_path(repo, &request.path), true)?, CheckedKind::EditFile(request))
        }
        BatchItemRequest::MoveFile { path, destination: given, expected_hash } => {
            let from = source(path, resolve_repo_parent(repo, path), false)?;
            let destination = slashed_path(&normalise_repo_path(given).map_err(refuse)?);
            check_side(repo, walls, kept, given, &destination, false)?;
            files::check_new_folders(repo, walls, Path::new(&destination))
                .map_err(|error| files_refusal(given, error))?;
            (from, CheckedKind::Move { destination, expected_hash: expected_hash.as_ref() })
        }
        BatchItemRequest::DeleteFile { path, expected_hash } => {
            let from = source(path, resolve_repo_parent(repo, path), false)?;
            (from, CheckedKind::Delete { expected_hash: expected_hash.as_ref() })
        }
    };
    Ok(Some(CheckedItem { path, target, kind }))
}

/// One path of an item, `given` as the caller wrote it and `relative` as normalised, checked against the walls and
/// then the kept records.
fn check_side(
    repo: &Path,
    walls: Option<&str>,
    kept: &[files::Kept],
    given: &str,
    relative: &str,
    follow: bool,
) -> Result<(), Box<Answer>> {
    files::resolve_path(repo, walls, Path::new(relative), follow).map_err(|error| files_refusal(given, error))?;
    match kept_overlap(repo, &[given.to_string()], kept) {
        Some((record, path)) => Err(Box::new(kept_refusal(Verb::Batch, record, &path))),
        None => Ok(()),
    }
}

/// A files refusal of the path `given` as the batch's answer: leading outside the root in the cli's own sentence,
/// any other refusal in the files crate's words.
fn files_refusal(given: &str, error: files::FilesError) -> Box<Answer> {
    if error.is_outside_root() {
        let reason = format!("`{given}` leads out of the repository.");
        return Box::new(file_answer(Verb::Batch, Outcome::Refused, Vec::new(), Some(reason)));
    }
    Box::new(files_error_answer(Verb::Batch, error))
}
