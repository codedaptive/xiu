use super::file_change_from_record;
use crate::answer::{file_answer, files_error_answer, ting_catch_up, Answer, FileChange, Outcome};
use crate::args::{Verb, VerbCall};
use edits::tell_ting;
use serde_json::Value;
use std::path::Path;

pub fn run_undo(
    disk: &dyn files::Disk,
    call: &VerbCall,
    repo: &Path,
    walls: Option<&str>,
    ting: &dyn ting::Ting,
) -> Answer {
    let batch_id = call.args.get("batch_id").and_then(Value::as_str).unwrap_or_default();
    let undone = if call.dry_run {
        files::plan_undo_on(disk, repo, walls, batch_id)
    } else {
        files::undo_batch_on(disk, repo, walls, batch_id)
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
        answer.ting_told = false;
        answer.next = ting_catch_up(&paths);
    }
    answer
}
