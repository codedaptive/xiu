// A1 `symbol`: one symbol's place and source, by id or name.
use crate::parse_symbol::parse_symbol;
use crate::run_ccting::run_ccting;
use crate::symbol_answer::SymbolAnswer;
use crate::ting_error::TingError;
use std::path::Path;

/// A1: the symbol `id_or_name` names in `repo`: found with its place and source, the candidates when a name
/// matches more than one, stale with only the disk hash when its file changed since Ting indexed it, or not found.
pub fn symbol(repo: &Path, id_or_name: &str) -> Result<SymbolAnswer, TingError> {
    parse_symbol(&run_ccting(repo, "symbol", &[id_or_name], None)?)
}
