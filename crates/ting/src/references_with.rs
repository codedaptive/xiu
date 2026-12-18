use crate::ccting_runner::CctingRunner;
use crate::lookup::Lookup;
use crate::parse_lookup::parse_lookup;
use crate::references_answer::ReferencesAnswer;
use crate::ting_error::TingError;
use std::path::Path;

pub(crate) fn references_with(
    runner: &dyn CctingRunner,
    repo: &Path,
    id_or_name: &str,
) -> Result<Lookup<ReferencesAnswer>, TingError> {
    parse_lookup(&runner.run(repo, "references", &[id_or_name], None)?)
}
