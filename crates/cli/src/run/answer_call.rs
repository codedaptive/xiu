use super::{check_call, report_recovery, CheckedCall};
use crate::answer::{ting_unavailable, Answer};
use crate::args::{UsageError, VerbCall};
use crate::batch_verbs::{run_batch, run_recovery, run_undo};
use crate::file_verbs::{run_edit_file, run_write};
use edits::TingClient;
use std::path::Path;

/// Answers one command in the repository `repo`. The usage checks run first (`check_call`), so a call that cannot
/// be read is a usage error and changes nothing, recovery included. Then recovery: every batch a killed run left
/// pending is undone (under `--dry-run`, only checked); a record it must refuse answers the command instead. Then
/// the command runs, and its answer reports the recovery (`report_recovery`: the batches listed in `recovered`,
/// and Ting told of the files put back). A symbol command answers `unavailable` while `ting` does not answer the
/// part it needs.
pub fn answer_call(call: &VerbCall, repo: &Path, ting: &dyn TingClient) -> Result<Answer, UsageError> {
    let checked = check_call(call, ting)?;
    let records = match run_recovery(call.verb, repo, call.dry_run) {
        Ok(records) => records,
        Err(answer) => return Ok(*answer),
    };
    let mut answer = match checked {
        CheckedCall::EditFile(request) => run_edit_file(&request, repo, ting),
        CheckedCall::Write(request) => run_write(&request, repo, ting),
        CheckedCall::Batch(requests) => run_batch(call, &requests, repo, ting),
        CheckedCall::Undo => run_undo(call, repo, ting),
        CheckedCall::Unavailable => ting_unavailable(call.verb),
    };
    report_recovery(&mut answer, &records, call.dry_run, repo, ting);
    Ok(answer)
}
