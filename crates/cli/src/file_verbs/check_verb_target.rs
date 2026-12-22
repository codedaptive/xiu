use crate::answer::{files_error_answer, Answer};
use crate::args::Verb;
use files::{check_target_on, TargetOp};
use std::path::Path;

pub fn check_verb_target(
    disk: &dyn files::Disk,
    verb: Verb,
    repo: &Path,
    walls: Option<&str>,
    relative: &str,
    op: TargetOp,
) -> Result<(), Box<Answer>> {
    check_target_on(disk, repo, walls, Path::new(relative), op)
        .map_err(|error| Box::new(files_error_answer(verb, error)))
}
