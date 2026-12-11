use super::named_as;
use crate::answer::{files_error_answer, Answer};
use crate::args::Verb;
use files::{check_target, TargetOp};
use std::path::Path;

pub fn check_verb_target(
    verb: Verb,
    repo: &Path,
    walls: Option<&str>,
    target: &Path,
    relative: &str,
    op: TargetOp,
) -> Result<(), Box<Answer>> {
    check_target(repo, walls, target, op)
        .map_err(|error| Box::new(files_error_answer(verb, named_as(error, target, relative))))
}
