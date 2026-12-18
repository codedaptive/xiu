use crate::parse::parse_symbols_in;
use crate::process::CctingRunner;
use crate::symbols_in_answer::SymbolsInAnswer;
use crate::ting_error::TingError;
use std::path::Path;

pub(crate) fn symbols_in_with(
    runner: &dyn CctingRunner,
    repo: &Path,
    file: &str,
) -> Result<SymbolsInAnswer, TingError> {
    parse_symbols_in(&runner.run(repo, "symbols-in", &[file], None)?)
}
