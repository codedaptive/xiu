use super::files_error_answer;
use crate::answer::{Answer, Recovered};
use crate::args::Verb;
use files::Recovered as RecordRecovered;
use std::path::Path;

/// Recovery, run before every command that works in the repository `repo`: undoes every batch a killed run left
/// pending, or under `--dry-run` checks what would be undone and writes nothing, and lists each batch. A record the
/// files crate refuses (a file at neither side of it) stops the command with that answer, its reason naming the
/// record relative to the repository; on a real run, records before it in path order are already undone.
// The error is the call's one answer, made at most once per call, so boxing it saves nothing.
#[allow(clippy::result_large_err)]
pub fn run_recovery(verb: Verb, repo: &Path, dry_run: bool) -> Result<Vec<Recovered>, Answer> {
    let recovered = if dry_run { files::plan_recovery(repo) } else { files::recover(repo) };
    match recovered {
        Ok(records) => Ok(records
            .into_iter()
            .map(|record: RecordRecovered| Recovered { batch_id: record.batch_id, planned: dry_run })
            .collect()),
        Err(error) => Err(files_error_answer(verb, repo, error)),
    }
}
