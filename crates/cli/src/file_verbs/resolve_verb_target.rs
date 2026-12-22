use super::{check_verb_target, resolve_repo_path};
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
    let (path, _) = resolve_repo_path(disk, repo, path)
        .map_err(|reason| Box::new(file_answer(verb, Outcome::Refused, Vec::new(), Some(reason))))?;
    check_verb_target(verb, repo, walls, &path, op)?;
    Ok(path)
}
