use super::{check_call, overlap_refusal, report_recovery, CheckedCall};
use crate::answer::{ting_unavailable, Answer};
use crate::args::{UsageError, VerbCall};
use crate::batch_verbs::{run_batch, run_undo};
use crate::file_verbs::{run_edit_file, run_write};
use edits::TingClient;
use std::path::Path;

/// Answers one command in the repository `repo` inside the zone `walls`. The usage checks run first (`check_call`),
/// so a call that cannot be read is a usage error and changes nothing, recovery included. Then `overlap_refusal`:
/// for `undo`, the batch's record is read without writing; then recovery undoes every batch a killed run left
/// pending (under `--dry-run`, only checks), keeping whole each record that names paths outside the walls. When
/// recovery stops (a record it must refuse, or a disk failure), when the undo's record is refused, or when a path of
/// a write, edit-file or undo overlaps a kept record, that answer is the command's and the command does not run.
/// Otherwise the command runs; a batch is given the kept records to check each item's paths against. Either answer
/// reports the recovery (`report_recovery`: the batches undone before any stop listed in `recovered`, the kept records
/// in `kept` with the step to recover them, and Ting told of the files put back). A symbol command answers
/// `unavailable` while `ting` does not answer the part it needs.
pub fn answer_call(
    call: &VerbCall,
    repo: &Path,
    walls: Option<&str>,
    ting: &dyn TingClient,
) -> Result<Answer, UsageError> {
    let checked = check_call(call, ting)?;
    let (records, stop) = overlap_refusal(call, &checked, repo, walls);
    let mut answer = stop.unwrap_or_else(|| match checked {
        CheckedCall::EditFile(request) => run_edit_file(&request, repo, walls, ting),
        CheckedCall::Write(request) => run_write(&request, repo, walls, ting),
        CheckedCall::Batch(requests) => run_batch(call, &requests, repo, walls, &records.kept, ting),
        CheckedCall::Undo => run_undo(call, repo, walls, ting),
        CheckedCall::Unavailable => ting_unavailable(call.verb),
    });
    report_recovery(&mut answer, &records, call.dry_run, repo, ting);
    Ok(answer)
}
