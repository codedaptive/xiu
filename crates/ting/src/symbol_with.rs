use crate::ccting_runner::CctingRunner;
use crate::parse_symbol::parse_symbol;
use crate::symbol_answer::SymbolAnswer;
use crate::ting_error::TingError;
use std::path::Path;

pub(crate) fn symbol_with(
    runner: &dyn CctingRunner,
    repo: &Path,
    id_or_name: &str,
) -> Result<SymbolAnswer, TingError> {
    parse_symbol(&runner.run(repo, "symbol", &[id_or_name], None)?)
}
