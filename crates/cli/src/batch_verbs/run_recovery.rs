use crate::answer::{files_error_answer, Answer};
use crate::args::Verb;
use std::path::Path;

pub fn run_recovery(
    disk: &dyn files::Disk,
    verb: Verb,
    repo: &Path,
    walls: Option<&str>,
    dry_run: bool,
) -> (files::RecoveryReport, Option<Answer>) {
    let mut report =
        if dry_run { files::plan_recovery_on(disk, repo, walls) } else { files::recover_on(disk, repo, walls) };
    let stop = report.stopped.take().map(|error| files_error_answer(verb, error));
    (report, stop)
}
