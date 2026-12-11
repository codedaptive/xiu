use super::{file_change_from_record, files_error_answer};
use crate::answer::{file_answer, ting_catch_up, Answer, FileChange, Outcome};
use crate::args::{Verb, VerbCall};
use edits::{tell_ting, TingClient};
use serde_json::Value;
use std::path::Path;

/// `undo <batch_id>` in the repository `repo` inside the zone `walls`: the files crate puts back every file the
/// finished batch changed, or under `--dry-run` says what it would put back. An undo already done restores nothing
/// and says so. An unknown id, a pending batch or a file changed since the batch is refused or stale, with paths
/// relative to the repository; `overlap_refusal` judges the batch's record before recovery runs, so a pending id is
/// refused as pending there, and a call reaching this function names a finished batch. After a real undo Ting is
/// told once of every path restored; when it is not, the reason carries why and the next step says how to catch it
/// up.
pub fn run_undo(call: &VerbCall, repo: &Path, walls: Option<&str>, ting: &dyn TingClient) -> Answer {
    let batch_id = call.args.get("batch_id").and_then(Value::as_str).unwrap_or_default();
    let undone = if call.dry_run {
        files::plan_undo_within(repo, walls, batch_id)
    } else {
        files::undo_batch_within(repo, walls, batch_id)
    };
    let outcome = match undone {
        Ok(outcome) => outcome,
        Err(error) => return files_error_answer(Verb::Undo, error),
    };
    let kind = if call.dry_run { Outcome::Planned } else { Outcome::Written };
    let files: Vec<FileChange> = outcome.files.iter().map(file_change_from_record).collect();
    let reason = outcome.already_done.then(|| "nothing to undo: already undone".to_string());
    let paths: Vec<String> = files.iter().map(|file| file.path.clone()).collect();
    let mut answer = file_answer(Verb::Undo, kind, files, reason);
    answer.batch_id = Some(outcome.batch_id);
    if call.dry_run {
        return answer;
    }
    let changed: Vec<&str> = paths.iter().map(String::as_str).collect();
    if let Some(note) = tell_ting(ting, repo, &changed) {
        answer.reason = Some(note);
        answer.next = ting_catch_up(&paths);
    }
    answer
}
