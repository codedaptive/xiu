use super::check_path_target;
use crate::answer::Answer;
use crate::args::Verb;
use std::path::Path;

pub fn check_edit_target(
    verb: Verb,
    repo: &Path,
    walls: Option<&str>,
    kept: &[files::Kept],
    path: &str,
) -> Result<(), Box<Answer>> {
    check_path_target(verb, repo, walls, kept, path, files::TargetOp::Write)
}
