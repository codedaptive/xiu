use crate::ccting_runner::CctingRunner;
use crate::changed_answer::ChangedAnswer;
use crate::parse_answer::parse_answer;
use crate::ting_error::TingError;
use std::path::Path;

pub(crate) fn changed_with(
    runner: &dyn CctingRunner,
    repo: &Path,
    paths: &[&str],
) -> Result<ChangedAnswer, TingError> {
    parse_answer(&runner.run(repo, "changed", paths, None)?)
}
