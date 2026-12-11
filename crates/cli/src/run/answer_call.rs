use super::{check_call, report_recovery, CheckedCall};
use crate::answer::{ting_unavailable, Answer};
use crate::args::{UsageError, VerbCall};
use crate::batch_verbs::{run_batch, run_recovery, run_undo};
use crate::file_verbs::{run_edit_file, run_write};
use edits::TingClient;
use std::path::Path;

/// Answers one command in the repository `repo` inside the zone `walls`. The usage checks run first (`check_call`),
/// so a call that cannot be read is a usage error and changes nothing, recovery included. Then recovery: every batch
/// a killed run left pending is undone (under `--dry-run`, only checked); when recovery stops (a record it must
/// refuse, or a disk failure), the stop answers the command instead and the command does not run. Either answer
/// reports the recovery (`report_recovery`: the batches undone before any stop listed in `recovered`, and Ting told
/// of the files put back). A symbol command answers `unavailable` while `ting` does not answer the part it needs.
pub fn answer_call(
    call: &VerbCall,
    repo: &Path,
    walls: Option<&str>,
    ting: &dyn TingClient,
) -> Result<Answer, UsageError> {
    let checked = check_call(call, ting)?;
    let (records, stop) = run_recovery(call.verb, repo, walls, call.dry_run);
    let mut answer = stop.unwrap_or_else(|| match checked {
        CheckedCall::EditFile(request) => run_edit_file(&request, repo, walls, ting),
        CheckedCall::Write(request) => run_write(&request, repo, walls, ting),
        CheckedCall::Batch(requests) => run_batch(call, &requests, repo, walls, ting),
        CheckedCall::Undo => run_undo(call, repo, walls, ting),
        CheckedCall::Unavailable => ting_unavailable(call.verb),
    });
    report_recovery(&mut answer, &records, call.dry_run, repo, ting);
    Ok(answer)
}
