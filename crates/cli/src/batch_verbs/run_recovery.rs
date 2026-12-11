use super::files_error_answer;
use crate::answer::Answer;
use crate::args::Verb;
use std::path::Path;

/// Recovery, run before every command that works in the repository `repo`: undoes every batch a killed run left
/// pending, or under `--dry-run` checks what would be undone and writes nothing, and returns the files crate's
/// record of each batch and the files it put back. A record the files crate refuses (a file at neither side of it)
/// stops the command with that answer, its reason naming the record relative to the repository; on a real run,
/// records before it in path order are already undone.
pub fn run_recovery(verb: Verb, repo: &Path, dry_run: bool) -> Result<Vec<files::Recovered>, Box<Answer>> {
    let recovered = if dry_run { files::plan_recovery(repo) } else { files::recover(repo) };
    recovered.map_err(|error| Box::new(files_error_answer(verb, error)))
}
