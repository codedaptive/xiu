use super::files_error_answer;
use crate::answer::Answer;
use crate::args::Verb;
use std::path::Path;

/// Recovery, run before every command that works in the repository `repo` inside the zone `walls`: undoes every
/// batch a killed run left pending, or under `--dry-run` checks what would be undone and writes nothing. Returns the
/// files crate's report with its stop taken out (`stopped` is None): each batch undone (planned) before any stop,
/// with the files it put back, and each pending record kept whole because it names paths outside the walls. The
/// second value is the stop's answer when recovery stopped (a record it refuses, its reason naming the record
/// relative to the repository, or a disk failure).
pub fn run_recovery(
    verb: Verb,
    repo: &Path,
    walls: Option<&str>,
    dry_run: bool,
) -> (files::RecoveryReport, Option<Answer>) {
    let mut report =
        if dry_run { files::plan_recovery_within(repo, walls) } else { files::recover_within(repo, walls) };
    let stop = report.stopped.take().map(|error| files_error_answer(verb, error));
    (report, stop)
}
