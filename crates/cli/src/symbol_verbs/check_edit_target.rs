use crate::answer::{file_answer, files_error_answer, Answer, Outcome};
use crate::args::Verb;
use crate::file_verbs::leads_out_reason;
use crate::kept::{kept_overlap, kept_refusal};
use std::path::Path;

pub fn check_edit_target(
    verb: Verb,
    repo: &Path,
    walls: Option<&str>,
    kept: &[files::Kept],
    path: &str,
) -> Result<(), Box<Answer>> {
    if let Err(error) = files::check_target(repo, walls, Path::new(path), files::TargetOp::Write) {
        if error.is_outside_root() {
            return Err(Box::new(file_answer(verb, Outcome::Refused, Vec::new(), Some(leads_out_reason(path)))));
        }
        return Err(Box::new(files_error_answer(verb, error)));
    }
    if let Some((record, overlap)) = kept_overlap(repo, &[path.to_owned()], kept) {
        return Err(Box::new(kept_refusal(verb, record, &overlap)));
    }
    Ok(())
}
