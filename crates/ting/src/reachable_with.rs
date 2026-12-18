use crate::ccting_runner::CctingRunner;
use crate::lookup::Lookup;
use crate::parse_lookup::parse_lookup;
use crate::reachable_answer::ReachableAnswer;
use crate::ting_error::TingError;
use std::path::Path;

pub(crate) fn reachable_with(
    runner: &dyn CctingRunner,
    repo: &Path,
    id_or_name: &str,
) -> Result<Lookup<ReachableAnswer>, TingError> {
    parse_lookup(&runner.run(repo, "reachable", &[id_or_name], None)?)
}
