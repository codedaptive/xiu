use crate::parse::parse_symbols_in;
use crate::process::LiveRunner;
use crate::process::symbols_in_with;
use crate::symbols_in_answer::SymbolsInAnswer;
use crate::ting_error::TingError;
use std::path::Path;

pub fn symbols_in(repo: &Path, file: &str) -> Result<SymbolsInAnswer, TingError> {
    symbols_in_with(&LiveRunner, repo, file, parse_symbols_in)
}
