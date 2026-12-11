use super::{check_verb_target, resolve_repo_path};
use crate::answer::{file_answer, Answer, Outcome};
use crate::args::Verb;
use files::TargetOp;
use std::path::{Path, PathBuf};

/// A file verb's `path` resolved in the repository `repo` (`resolve_repo_path`) and its target refused as the files
/// form `op` names would refuse it (`check_verb_target`, inside `repo` and the zone `walls`), before any file is read:
/// the relative path with forward slashes and the absolute target, or the `verb`'s refused answer.
pub fn resolve_verb_target(
    verb: Verb,
    repo: &Path,
    walls: Option<&str>,
    path: &str,
    op: TargetOp,
) -> Result<(String, PathBuf), Box<Answer>> {
    let (path, target) = resolve_repo_path(repo, path)
        .map_err(|reason| Box::new(file_answer(verb, Outcome::Refused, Vec::new(), Some(reason))))?;
    check_verb_target(verb, repo, walls, &target, op)?;
    Ok((path, target))
}
