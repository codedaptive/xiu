use crate::parse::parse_symbol;
use crate::process::LiveRunner;
use crate::process::symbol_with;
use crate::symbol_answer::SymbolAnswer;
use crate::ting_error::TingError;
use std::path::Path;

pub fn symbol(repo: &Path, id_or_name: &str) -> Result<SymbolAnswer, TingError> {
    symbol_with(&LiveRunner, repo, id_or_name, parse_symbol)
}
