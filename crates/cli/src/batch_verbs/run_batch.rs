use super::{batch_item_from_json, files_error_answer, notify_changed, plan_batch_items, BatchItemRequest, PlanStop};
use super::PlannedBatch;
use crate::answer::{file_answer, Answer, Outcome};
use crate::args::{UsageError, Verb, VerbCall};
use edits::TingClient;
use files::BatchOutcome;
use serde_json::Value;
use std::path::Path;

/// `batch` in the repository `repo`: reads each item (one that cannot be read is a usage error naming it), checks
/// and plans every item, then has the files crate write them all as one, or under `--dry-run` check them against
/// the disk. The batch id is the hash of the items' JSON; serde_json keeps object keys sorted, so the id does not
/// depend on the order the caller gave them in. A repeat of a finished batch changes nothing and says so, with no
/// files listed. After a real write Ting is told once of every path written; when it is not, the reason carries
/// why and the next step says how to catch it up.
pub fn run_batch(call: &VerbCall, repo: &Path, ting: &dyn TingClient) -> Result<Answer, UsageError> {
    let Some(items) = call.args.get("items").and_then(Value::as_array) else {
        return Err(UsageError { message: "`items` must be an array of items".to_string() });
    };
    let requests = items
        .iter()
        .enumerate()
        .map(|(index, item)| {
            let usage = |problem: String| UsageError { message: format!("item {index}: {problem}") };
            batch_item_from_json(item, call.dry_run).map_err(usage)
        })
        .collect::<Result<Vec<_>, _>>()?;
    let canonical = Value::Array(items.clone()).to_string().into_bytes();
    let (planned, outcome) = match write_batch(call.dry_run, repo, &canonical, &requests, ting) {
        Ok(written) => written,
        Err(PlanStop::Answer(answer)) => return Ok(*answer),
        Err(PlanStop::Usage(error)) => return Err(error),
    };
    let kind = if call.dry_run { Outcome::Planned } else { Outcome::Written };
    let reason = if outcome.already_done { Some("already written; nothing changed".to_string()) } else { planned.note };
    let mut answer = file_answer(Verb::Batch, kind, planned.files, reason);
    answer.batch_id = Some(outcome.batch_id);
    if call.dry_run || outcome.already_done {
        return Ok(answer);
    }
    if let Some(note) = notify_changed(ting, repo, &planned.changed) {
        answer.reason = Some(match answer.reason.take() {
            Some(parse) => format!("{parse}; {note}"),
            None => note,
        });
        answer.next = format!(
            "run ccting changed {} once Code Chi Ting answers, or let its watcher catch up",
            planned.changed.join(" ")
        );
    }
    Ok(answer)
}

/// A repeat is recognised first, by asking the files crate about the batch id with no items: it reads only the
/// batch's own record and the files it names, and the items could not be planned again anyway, since the first run
/// changed the files they name. Anything else is planned, then written as one (only checked under `dry_run`).
fn write_batch(
    dry_run: bool,
    repo: &Path,
    canonical: &[u8],
    requests: &[BatchItemRequest],
    ting: &dyn TingClient,
) -> Result<(PlannedBatch, BatchOutcome), PlanStop> {
    let files_stop = |error| PlanStop::Answer(Box::new(files_error_answer(Verb::Batch, repo, error)));
    let repeat = files::plan_batch(repo, canonical, &[]).map_err(files_stop)?;
    if repeat.already_done {
        return Ok((PlannedBatch::default(), repeat));
    }
    let planned = plan_batch_items(repo, requests, ting)?;
    let written = if dry_run {
        files::plan_batch(repo, canonical, &planned.items)
    } else {
        files::apply_batch(repo, canonical, &planned.items)
    };
    Ok((planned, written.map_err(files_stop)?))
}
