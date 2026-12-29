use super::{check_call, overlap_refusal, report_recovery, CheckedCall};
use crate::answer::{ting_unavailable, Answer};
use crate::args::{UsageError, VerbCall};
use crate::batch_verbs::{run_batch, run_undo, WriteScope};
use crate::file_verbs::{run_edit_file, run_write};
use crate::symbol_verbs::{run_delete, run_edit, run_inline, run_move, run_rename};
use std::path::Path;

pub fn answer_call(
    disk: &dyn files::Disk,
    call: &VerbCall,
    repo: &Path,
    walls: Option<&str>,
    ting: &dyn ting::Ting,
    stop: Option<&dyn files::StopHook>,
    env: &dyn Fn(&str) -> Option<String>,
) -> Result<Answer, UsageError> {
    let checked = check_call(call, ting)?;
    let scope = WriteScope { disk, repo, walls, stop };
    let (records, refusal) = overlap_refusal(disk, call, &checked, repo, walls);
    let mut answer = refusal.unwrap_or_else(|| match checked {
        CheckedCall::Edit(request) => run_edit(disk, &request, repo, walls, &records.kept, ting),
        CheckedCall::Rename(request) => run_rename(&request, call, scope, &records.kept, ting),
        CheckedCall::Move(request) => run_move(&request, call, scope, &records.kept, ting, env),
        CheckedCall::Inline(request) => run_inline(&request, call, scope, &records.kept, ting),
        CheckedCall::Delete(request) => run_delete(&request, call, scope, &records.kept, ting),
        CheckedCall::EditFile(request) => run_edit_file(disk, &request, repo, walls, ting),
        CheckedCall::Write(request) => run_write(disk, &request, repo, walls, ting),
        CheckedCall::Batch(requests) => run_batch(call, &requests, scope, &records.kept, ting),
        CheckedCall::Undo => run_undo(disk, call, repo, walls, ting),
        CheckedCall::Unavailable => ting_unavailable(call.verb),
    });
    report_recovery(&mut answer, &records, call.dry_run, repo, ting);
    Ok(answer)
}
