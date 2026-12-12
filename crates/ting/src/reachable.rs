// B2 `reachable`: who reaches a symbol and from where.
use crate::lookup::Lookup;
use crate::parse_lookup::parse_lookup;
use crate::reachable_answer::ReachableAnswer;
use crate::run_ccting::run_ccting;
use crate::ting_error::TingError;
use std::path::Path;

/// B2: who in `repo` reaches the symbol `id_or_name`, and whether anything reaches it from outside; the
/// candidates when a name matches more than one symbol, not found, or not caught up.
pub fn reachable(repo: &Path, id_or_name: &str) -> Result<Lookup<ReachableAnswer>, TingError> {
    parse_lookup(&run_ccting(repo, "reachable", &[id_or_name], None)?)
}
