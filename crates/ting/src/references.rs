// B1 `references`: every place a symbol is named.
use crate::lookup::Lookup;
use crate::parse_lookup::parse_lookup;
use crate::references_answer::ReferencesAnswer;
use crate::run_ccting::run_ccting;
use crate::ting_error::TingError;
use std::path::Path;

/// B1: every place in `repo` that names the symbol `id_or_name`, with each file's hash; the candidates when a
/// name matches more than one symbol, not found, or not caught up.
pub fn references(repo: &Path, id_or_name: &str) -> Result<Lookup<ReferencesAnswer>, TingError> {
    parse_lookup(&run_ccting(repo, "references", &[id_or_name], None)?)
}
