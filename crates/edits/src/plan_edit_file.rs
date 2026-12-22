use crate::plan_draft::PlanDraft;
use crate::plan_skeleton::plan_skeleton;
use crate::{plan_string_edit, BaseHash, EditFileRequest, FileRefusal, Outcome};
use crate::{PlannedWrite, PlanRefusal, RefusalCause, TingClient};
use std::path::Path;

pub fn plan_edit_file<T: TingClient + ?Sized>(
    repo: &Path,
    path: &str,
    request: &EditFileRequest,
    current: Option<&[u8]>,
    ting: &T,
) -> Result<PlannedWrite, FileRefusal> {
    let base_hash = request.base_hash.clone().map(BaseHash::Hash);
    plan_skeleton(ting, repo, path, base_hash.as_ref(), current, |_| {
        let Some(bytes) = current else {
            return Err(refused(
                RefusalCause::FileMissing,
                format!("{path} does not exist; edit-file changes an existing file, use write to create one."),
            ));
        };
        let text = std::str::from_utf8(bytes).map_err(|_| {
            refused(RefusalCause::NotUtf8, format!("{path} is not UTF-8 text, so edit-file cannot match text in it."))
        })?;
        let eol = files::detect_eol(text);
        let plan = plan_string_edit(
            text,
            &files::to_eol(&request.old_string, eol),
            &files::to_eol(&request.new_string, eol),
            request.replace_all,
        )
        .map_err(|refusal| {
            let cause = match refusal {
                PlanRefusal::EmptyOldString => RefusalCause::OldTextEmpty,
                PlanRefusal::NotFound => RefusalCause::OldTextNotFound,
                PlanRefusal::Ambiguous { .. } => RefusalCause::OldTextAmbiguous,
            };
            refused(cause, refusal.to_string())
        })?;
        Ok(PlanDraft { new_text: plan.new_text, lines_changed: plan.lines_changed, eol, create: false })
    })
}

fn refused(cause: RefusalCause, reason: String) -> FileRefusal {
    FileRefusal::caused(cause, Outcome::Refused, reason)
}
