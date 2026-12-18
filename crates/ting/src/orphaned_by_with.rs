use crate::ccting_runner::CctingRunner;
use crate::lookup::Lookup;
use crate::orphaned_by_answer::OrphanedByAnswer;
use crate::parse_lookup::parse_lookup;
use crate::ting_error::TingError;
use std::path::Path;

pub(crate) fn orphaned_by_with(
    runner: &dyn CctingRunner,
    repo: &Path,
    ids: &[&str],
) -> Result<Lookup<OrphanedByAnswer>, TingError> {
    parse_lookup(&runner.run(repo, "orphaned-by", ids, None)?)
}
