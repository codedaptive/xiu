use super::{kept_overlap_resolved, kept_refusal};
use crate::answer::{files_error_answer, Answer};
use crate::args::Verb;
use std::path::Path;

pub fn check_path_target(
    disk: &dyn files::Disk,
    verb: Verb,
    repo: &Path,
    walls: Option<&str>,
    kept: &[files::Kept],
    path: &str,
    op: files::TargetOp,
) -> Result<(), Box<Answer>> {
    files::check_target_on(disk, repo, walls, Path::new(path), op)
        .map_err(|error| Box::new(files_error_answer(verb, error)))?;
    if let Some((record, overlap)) = kept_overlap_resolved(disk, repo, path, kept) {
        return Err(Box::new(kept_refusal(verb, record, &overlap)));
    }
    Ok(())
}
