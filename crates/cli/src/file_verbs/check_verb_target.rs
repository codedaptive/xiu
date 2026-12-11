use crate::answer::Answer;
use crate::args::Verb;
use crate::batch_verbs::files_error_answer;
use files::{check_target, TargetOp};
use std::path::Path;

/// Refuses a file verb's resolved `target` (absolute, from `resolve_repo_path`) as the files form `op` names would
/// before it writes, inside `repo` and the zone `walls` (`None` sets none): a link leading out of the walls, a create
/// onto anything at the path, a folder at the path. It reads no file contents, so a dry run answers as the real run.
pub fn check_verb_target(
    verb: Verb,
    repo: &Path,
    walls: Option<&str>,
    target: &Path,
    op: TargetOp,
) -> Result<(), Box<Answer>> {
    check_target(repo, walls, target, op).map_err(|error| Box::new(files_error_answer(verb, error)))
}
