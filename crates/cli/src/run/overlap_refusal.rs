use super::{call_paths, CheckedCall};
use crate::answer::{files_error_answer, Answer};
use crate::args::{Verb, VerbCall};
use crate::batch_verbs::run_recovery;
use crate::kept::{kept_overlap, kept_refusal};
use serde_json::Value;
use std::path::Path;

/// Runs recovery before the command in the repository `repo` inside the zone `walls`, and returns its report (its
/// stop taken out) with the answer that stops the command, if any. For `undo`, the batch's record is first read
/// without writing (`plan_undo_within`), so the undo is judged on its record as it was before recovery ran. The
/// answer that stops the command is the first that applies: recovery's stop; the undo plan's error (a pending id
/// is refused as pending, an unknown one as unknown); `kept_refusal` when one of the command's paths (`call_paths`:
/// write, edit-file and undo; a batch names none, as `check_item_paths` checks each item) overlaps a record recovery
/// kept whole (`kept_overlap`). Otherwise None, and the command runs.
pub fn overlap_refusal(
    call: &VerbCall,
    checked: &CheckedCall,
    repo: &Path,
    walls: Option<&str>,
) -> (files::RecoveryReport, Option<Answer>) {
    let plan = matches!(checked, CheckedCall::Undo).then(|| {
        let batch_id = call.args.get("batch_id").and_then(Value::as_str).unwrap_or_default();
        files::plan_undo_within(repo, walls, batch_id)
    });
    let (report, stop) = run_recovery(call.verb, repo, walls, call.dry_run);
    if stop.is_some() {
        return (report, stop);
    }
    let undo = match plan {
        Some(Err(error)) => return (report, Some(files_error_answer(Verb::Undo, error))),
        Some(Ok(outcome)) => Some(outcome),
        None => None,
    };
    let paths = call_paths(checked, undo.as_ref());
    let refusal = kept_overlap(repo, &paths, &report.kept).map(|(record, path)| kept_refusal(call.verb, record, &path));
    (report, refusal)
}

