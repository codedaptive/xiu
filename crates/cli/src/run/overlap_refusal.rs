use super::{call_paths, CheckedCall};
use crate::answer::{files_error_answer, Answer};
use crate::args::{Verb, VerbCall};
use crate::batch_verbs::run_recovery;
use crate::kept::{kept_overlap, kept_refusal};
use serde_json::Value;
use std::path::Path;

pub fn overlap_refusal(
    disk: &dyn files::Disk,
    call: &VerbCall,
    checked: &CheckedCall,
    repo: &Path,
    walls: Option<&str>,
) -> (files::RecoveryReport, Option<Answer>) {
    let plan = matches!(checked, CheckedCall::Undo).then(|| {
        let batch_id = call.args.get("batch_id").and_then(Value::as_str).unwrap_or_default();
        files::plan_undo_on(disk, repo, walls, batch_id)
    });
    let (report, stop) = run_recovery(disk, call.verb, repo, walls, call.dry_run);
    if stop.is_some() {
        return (report, stop);
    }
    let undo = match plan {
        Some(Err(error)) => return (report, Some(files_error_answer(Verb::Undo, error))),
        Some(Ok(outcome)) => Some(outcome),
        None => None,
    };
    let paths = call_paths(checked, undo.as_ref());
    let refusal = kept_overlap(disk, repo, &paths, &report.kept).map(|(record, path)| kept_refusal(call.verb, record, &path));
    (report, refusal)
}

