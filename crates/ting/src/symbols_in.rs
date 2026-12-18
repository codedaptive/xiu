use crate::live_runner::LiveRunner;
use crate::symbols_in_answer::SymbolsInAnswer;
use crate::ting_error::TingError;
use crate::typed_calls_with::symbols_in_with;
use std::path::Path;

pub fn symbols_in(repo: &Path, file: &str) -> Result<SymbolsInAnswer, TingError> {
    symbols_in_with(&LiveRunner, repo, file)
}
