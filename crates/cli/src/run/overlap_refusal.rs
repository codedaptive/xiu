use super::{call_paths, kept_overlap, CheckedCall};
use crate::answer::{file_answer, Answer, Outcome};
use crate::args::{Verb, VerbCall};
use crate::batch_verbs::{files_error_answer, run_recovery};
use serde_json::Value;
use std::path::Path;

/// Runs recovery before the command in the repository `repo` inside the zone `walls`, and returns its report (its
/// stop taken out) with the answer that stops the command, if any. For `undo`, the batch's record is first read
/// without writing (`plan_undo_within`), so the undo is judged on its record as it was before recovery ran. The
/// answer that stops the command is the first that applies: recovery's stop; the undo plan's error (a pending id
/// is refused as pending, an unknown one as unknown); a refusal when one of the command's paths (`call_paths`)
/// overlaps a record recovery kept whole (`kept_overlap`), its reason naming the path, the batch and the kept
/// paths, and its next step left empty for `report_recovery` to fill. Otherwise None, and the command runs.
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
    let refusal = kept_overlap(repo, &paths, &report.kept).map(|(record, path)| {
        let held: Vec<String> = record.paths.iter().map(|held| slash_joined(held)).collect();
        let reason = format!(
            "`{path}` overlaps batch {}, kept pending because it names paths outside the walls: {}",
            record.batch_id,
            held.join(", ")
        );
        let mut answer = file_answer(call.verb, Outcome::Refused, Vec::new(), Some(reason));
        answer.next = String::new();
        answer
    });
    (report, refusal)
}

fn slash_joined(path: &Path) -> String {
    path.iter().map(|part| part.to_string_lossy()).collect::<Vec<_>>().join("/")
}
