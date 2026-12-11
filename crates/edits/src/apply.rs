use crate::tell_ting::tell_ting;
use crate::{Applied, PlannedWrite, TingClient};
use files::FilesError;
use std::path::Path;

/// Writes a planned change to `target` whole: with `files::create_atomic` when the plan creates the file (so one
/// that appeared since the plan is not replaced, and the write fails with `FilesError::Exists`), else with
/// `files::write_atomic`. A failed write is returned as is and Ting is not told. After a good write Ting is told of
/// the change (A4) under `path` as the plan's entry names it, relative to `repo`; the answer's note joins the
/// plan's parse-check note and any note on telling Ting.
pub fn apply(repo: &Path, target: &Path, plan: &PlannedWrite, ting: &dyn TingClient) -> Result<Applied, FilesError> {
    if plan.create {
        files::create_atomic(target, &plan.bytes)?;
    } else {
        files::write_atomic(target, &plan.bytes)?;
    }
    let a4 = tell_ting(ting, repo, &[plan.entry.path.as_str()]);
    let ting_told = a4.is_none();
    let note = match (plan.note.clone(), a4) {
        (Some(parse), Some(told)) => Some(format!("{parse}; {told}")),
        (parse, told) => parse.or(told),
    };
    Ok(Applied { note, ting_told })
}
