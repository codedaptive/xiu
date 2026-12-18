use crate::live_runner::LiveRunner;
use crate::symbol_answer::SymbolAnswer;
use crate::ting_error::TingError;
use crate::typed_calls_with::symbol_with;
use std::path::Path;

pub fn symbol(repo: &Path, id_or_name: &str) -> Result<SymbolAnswer, TingError> {
    symbol_with(&LiveRunner, repo, id_or_name)
}
