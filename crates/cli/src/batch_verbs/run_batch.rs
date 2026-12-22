use super::{check_item_paths, file_change_from_record, plan_batch_items, BatchItemRequest, PlannedBatch, WriteScope};
use crate::answer::{file_answer, files_error_answer, ting_catch_up, Answer, Outcome};
use crate::args::{Verb, VerbCall};
use edits::{tell_ting, TingClient};
use files::BatchOutcome;
use serde_json::Value;

pub fn run_batch(
    call: &VerbCall,
    requests: &[BatchItemRequest],
    scope: WriteScope<'_>,
    kept: &[files::Kept],
    ting: &dyn TingClient,
) -> Answer {
    let canonical = call.args.get("items").map(Value::to_string).unwrap_or_default().into_bytes();
    let (planned, outcome) = match write_batch(call.dry_run, scope, kept, &canonical, requests, ting) {
        Ok(written) => written,
        Err(answer) => return *answer,
    };
    let kind = if call.dry_run { Outcome::Planned } else { Outcome::Written };
    let parse_checked = planned.note.is_none();
    let reason = if outcome.already_done { Some("already written; nothing changed".to_string()) } else { planned.note };
    let mut answer = file_answer(Verb::Batch, kind, planned.files, reason);
    answer.parse_checked = parse_checked;
    answer.batch_id = Some(outcome.batch_id);
    if call.dry_run {
        return answer;
    }
    if outcome.already_done {
        answer.repeated = true;
        return answer;
    }
    let changed: Vec<&str> = planned.changed.iter().map(String::as_str).collect();
    if let Some(note) = tell_ting(ting, scope.repo, &changed) {
        answer.reason = Some(match answer.reason.take() {
            Some(parse) => format!("{parse}; {note}"),
            None => note,
        });
        answer.ting_told = false;
        answer.next = ting_catch_up(&planned.changed);
    }
    answer
}

fn write_batch(
    dry_run: bool,
    scope: WriteScope<'_>,
    kept: &[files::Kept],
    canonical: &[u8],
    requests: &[BatchItemRequest],
    ting: &dyn TingClient,
) -> Result<(PlannedBatch, BatchOutcome), Box<Answer>> {
    let WriteScope { repo, walls, .. } = scope;
    let files_stop = |error| Box::new(files_error_answer(Verb::Batch, error));
    let checked = check_item_paths(repo, walls, kept, requests, ting)?;
    let repeat = files::plan_batch_within(repo, walls, canonical, &[]).map_err(files_stop)?;
    if repeat.already_done {
        let done = files::done_changes_within(repo, walls, &repeat.batch_id).map_err(files_stop)?.unwrap_or_default();
        let files = done.iter().map(file_change_from_record).collect();
        return Ok((PlannedBatch { files, ..PlannedBatch::default() }, repeat));
    }
    let planned = plan_batch_items(repo, walls, kept, checked, ting)?;
    let written = if dry_run {
        files::plan_batch_within(repo, walls, canonical, &planned.items)
    } else {
        files::apply_batch_with_stop(repo, walls, canonical, &planned.items, scope.stop)
    };
    Ok((planned, written.map_err(files_stop)?))
}
