use crate::answer::{ting_unavailable, Answer};
use crate::args::{UsageError, Verb, VerbCall};
use crate::batch_verbs::{run_batch, run_recovery, run_undo};
use crate::file_verbs::{run_edit_file, run_write};
use edits::TingClient;
use std::path::Path;

/// Answers one checked command in the repository `repo`. Recovery runs first: every batch a killed run left pending
/// is undone (under `--dry-run`, only checked) and listed in the answer's `recovered`; a record it must refuse
/// answers the command instead. Then `edit-file`, `write`, `batch` and `undo` run. A symbol command answers
/// `unavailable` while `ting` does not answer the part it needs, and is a usage error when it does (not in this
/// build yet). `stats` never reaches here: `run_main` and `serve --mcp` answer it from the savings log first.
pub fn answer_call(call: &VerbCall, repo: &Path, ting: &dyn TingClient) -> Result<Answer, UsageError> {
    let verb = call.verb;
    let recovered = match run_recovery(verb, repo, call.dry_run) {
        Ok(recovered) => recovered,
        Err(answer) => return Ok(answer),
    };
    let mut answer = match (verb, verb.ting_part()) {
        (Verb::EditFile, _) => run_edit_file(call, repo, ting),
        (Verb::Write, _) => run_write(call, repo, ting),
        (Verb::Batch, _) => run_batch(call, repo, ting),
        (Verb::Undo, _) => Ok(run_undo(call, repo, ting)),
        (_, Some(part)) if !ting.answers(part) => Ok(ting_unavailable(verb)),
        (_, _) => Err(UsageError { message: format!("`{}` is not in this build yet", verb.cli_name()) }),
    }?;
    answer.recovered = recovered;
    Ok(answer)
}
