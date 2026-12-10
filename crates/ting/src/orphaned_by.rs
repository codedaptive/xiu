// B3 `orphaned-by`: the symbols a deletion would leave reached by nothing.
use crate::lookup::Lookup;
use crate::orphaned_by_answer::OrphanedByAnswer;
use crate::parse_lookup::parse_lookup;
use crate::run_ccting::run_ccting;
use crate::ting_error::TingError;
use std::path::Path;

/// B3: the further symbols in `repo` that would be reached by nothing once the symbols `ids` are deleted; the
/// candidates when a name matches more than one symbol, or not found.
pub fn orphaned_by(repo: &Path, ids: &[&str]) -> Result<Lookup<OrphanedByAnswer>, TingError> {
    parse_lookup(&run_ccting(repo, "orphaned-by", ids, None)?)
}
