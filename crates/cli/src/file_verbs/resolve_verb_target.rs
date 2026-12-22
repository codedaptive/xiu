use super::check_verb_target;
use crate::answer::{file_answer, Answer, Outcome};
use crate::args::Verb;
use files::TargetOp;
use std::path::Path;

pub fn resolve_verb_target(
    disk: &dyn files::Disk,
    verb: Verb,
    repo: &Path,
    walls: Option<&str>,
    path: &str,
    op: TargetOp,
) -> Result<String, Box<Answer>> {
    let (path, _) = files::resolve_repo_path_on(disk, repo, path)
        .map_err(|reason| Box::new(file_answer(verb, Outcome::Refused, Vec::new(), Some(reason))))?;
    check_verb_target(disk, verb, repo, walls, &path, op)?;
    Ok(path)
}
