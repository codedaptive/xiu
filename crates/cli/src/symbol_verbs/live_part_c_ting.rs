use super::PartCTing;
use std::path::Path;
use ting::{ImportsAnswer, ModulePathAnswer, SymbolsInAnswer, TingError};

impl PartCTing for edits::LiveTing {
    fn module_path(&self, repo: &Path, file: &str, language: &str) -> Result<ModulePathAnswer, TingError> {
        ting::module_path(repo, file, language)
    }

    fn imports(&self, repo: &Path, file: &str) -> Result<ImportsAnswer, TingError> {
        ting::imports(repo, file)
    }

    fn symbols_in(&self, repo: &Path, file: &str) -> Result<SymbolsInAnswer, TingError> {
        ting::symbols_in(repo, file)
    }
}
