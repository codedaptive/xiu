use super::{check_item_paths, file_change_from_record, plan_batch_items, BatchItemRequest, PlannedBatch};
use crate::answer::{file_answer, files_error_answer, ting_catch_up, Answer, Outcome};
use crate::args::{Verb, VerbCall};
use edits::{tell_ting, TingClient};
use files::BatchOutcome;
use serde_json::Value;
use std::path::Path;

/// `batch` in the repository `repo` inside the zone `walls`, on the call's items already read (`read_batch_items`):
/// checks every item's paths against the root, the walls and the `kept` records recovery left whole, and then whether
/// any `edit` item can run (`check_item_paths`); then plans every item; then has the files crate write them all as
/// one, or under `--dry-run` check them against the disk. The batch id is the hash of the items' JSON; serde_json
/// keeps object keys sorted, so the id does not depend on the order the caller gave them in. A repeat of a finished
/// batch changes nothing and says so, listing the files its done record names; on a real run it is marked
/// `repeated`, so it saves nothing. After a real write Ting is told once of every path written; when it is not, the
/// reason carries why and the next step says how to catch it up.
pub fn run_batch(
    call: &VerbCall,
    requests: &[BatchItemRequest],
    repo: &Path,
    walls: Option<&str>,
    kept: &[files::Kept],
    ting: &dyn TingClient,
) -> Answer {
    let canonical = call.args.get("items").map(Value::to_string).unwrap_or_default().into_bytes();
    let (planned, outcome) = match write_batch(call.dry_run, repo, walls, kept, &canonical, requests, ting) {
        Ok(written) => written,
        Err(answer) => return *answer,
    };
    let kind = if call.dry_run { Outcome::Planned } else { Outcome::Written };
    let reason = if outcome.already_done { Some("already written; nothing changed".to_string()) } else { planned.note };
    let mut answer = file_answer(Verb::Batch, kind, planned.files, reason);
    answer.batch_id = Some(outcome.batch_id);
    if call.dry_run {
        return answer;
    }
    if outcome.already_done {
        answer.repeated = true;
        return answer;
    }
    let changed: Vec<&str> = planned.changed.iter().map(String::as_str).collect();
    if let Some(note) = tell_ting(ting, repo, &changed) {
        answer.reason = Some(match answer.reason.take() {
            Some(parse) => format!("{parse}; {note}"),
            None => note,
        });
        answer.next = ting_catch_up(&planned.changed);
    }
    answer
}

/// Every item's paths are checked first (pass 1: root, walls and `kept`, then Ting for `edit` items), before any
/// batch record is read. Then a repeat is recognised by asking the files crate about the batch id with no items: it
/// reads only the batch's own record and the files it names, and the items could not be planned again anyway, since
/// the first run changed the files they name. A repeat's files are the done record's changes
/// (`files::done_changes_within`), every path the record names held to the root and the walls.
/// Anything else is planned in item order (pass 2: what is at each target checked within `walls` before it is read),
/// then written as one (only checked under `dry_run`).
fn write_batch(
    dry_run: bool,
    repo: &Path,
    walls: Option<&str>,
    kept: &[files::Kept],
    canonical: &[u8],
    requests: &[BatchItemRequest],
    ting: &dyn TingClient,
) -> Result<(PlannedBatch, BatchOutcome), Box<Answer>> {
    let files_stop = |error| Box::new(files_error_answer(Verb::Batch, error));
    let checked = check_item_paths(repo, walls, kept, requests, ting)?;
    let repeat = files::plan_batch_within(repo, walls, canonical, &[]).map_err(files_stop)?;
    if repeat.already_done {
        let done = files::done_changes_within(repo, walls, &repeat.batch_id).map_err(files_stop)?.unwrap_or_default();
        let files = done.iter().map(file_change_from_record).collect();
        return Ok((PlannedBatch { files, ..PlannedBatch::default() }, repeat));
    }
    let planned = plan_batch_items(repo, walls, checked, ting)?;
    let written = if dry_run {
        files::plan_batch_within(repo, walls, canonical, &planned.items)
    } else {
        files::apply_batch_within(repo, walls, canonical, &planned.items)
    };
    Ok((planned, written.map_err(files_stop)?))
}
