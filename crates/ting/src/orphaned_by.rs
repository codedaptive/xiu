// B3 `orphaned-by`: the symbols a deletion would leave reached by nothing.
use crate::lookup::Lookup;
use crate::orphaned_by_answer::OrphanedByAnswer;
use crate::parse_lookup::parse_lookup;
use crate::run_ccting::run_ccting;
use crate::ting_error::TingError;
use std::path::Path;

/// B3: the further symbols in `repo` that would be reached by nothing once the symbols `ids` are deleted; the
/// candidates when a name matches more than one symbol, not found, or not caught up.
///
/// With several ids, the first that matches none or several decides the whole answer (`NotFound` or
/// `Ambiguous`). A `NotFound` message quotes the id that failed; an `Ambiguous` answer lists that id's matches
/// without naming it, so ask each id on its own to find which.
pub fn orphaned_by(repo: &Path, ids: &[&str]) -> Result<Lookup<OrphanedByAnswer>, TingError> {
    parse_lookup(&run_ccting(repo, "orphaned-by", ids, None)?)
}
