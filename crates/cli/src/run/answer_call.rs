use crate::answer::{ting_unavailable, Answer};
use crate::args::{UsageError, Verb, VerbCall};
use crate::file_verbs::{run_edit_file, run_write};
use edits::TingClient;
use std::path::Path;

/// Answers one checked command in the repository `repo`. `edit-file` and `write` run. A symbol command answers
/// `unavailable` while `ting` does not answer the part it needs, and is a usage error when it does (not in this
/// build yet); so are `batch` and `undo`, which wait on the files crate's batch record. `stats` never reaches here:
/// `run_main` and `serve --mcp` answer it from the savings log first.
pub fn answer_call(call: &VerbCall, repo: &Path, ting: &dyn TingClient) -> Result<Answer, UsageError> {
    let verb = call.verb;
    match (verb, verb.ting_part()) {
        (Verb::EditFile, _) => run_edit_file(call, repo, ting),
        (Verb::Write, _) => run_write(call, repo, ting),
        (_, Some(part)) if !ting.answers(part) => Ok(ting_unavailable(verb)),
        (_, Some(_)) => Err(UsageError { message: format!("`{}` is not in this build yet", verb.cli_name()) }),
        (_, None) => Err(UsageError {
            message: format!(
                "`{}` is not in this build yet: it comes with the files crate's batch record",
                verb.cli_name()
            ),
        }),
    }
}
