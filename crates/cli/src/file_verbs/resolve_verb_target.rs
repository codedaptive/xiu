use super::{check_verb_target, resolve_repo_path};
use crate::answer::{file_answer, Answer, Outcome};
use crate::args::Verb;
use files::TargetOp;
use std::path::{Path, PathBuf};

pub fn resolve_verb_target(
    verb: Verb,
    repo: &Path,
    walls: Option<&str>,
    path: &str,
    op: TargetOp,
) -> Result<(String, PathBuf), Box<Answer>> {
    let (path, target) = resolve_repo_path(repo, path)
        .map_err(|reason| Box::new(file_answer(verb, Outcome::Refused, Vec::new(), Some(reason))))?;
    check_verb_target(verb, repo, walls, &target, &path, op)?;
    Ok((path, target))
}
