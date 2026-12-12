use super::{FakeTing, PartCTing};
use std::path::Path;
use ting::{ImportsAnswer, ModulePathAnswer, SymbolsInAnswer, TingError};

impl PartCTing for FakeTing {
    fn module_path(&self, _repo: &Path, file: &str, language: &str) -> Result<ModulePathAnswer, TingError> {
        self.module_paths.get(&(file.into(), language.into())).cloned().unwrap_or(Err(TingError::NotAvailable))
    }

    fn inline_check(&self, _repo: &Path, id_or_name: &str) -> Result<ting::InlineCheckLookup, TingError> {
        self.inline_checks.get(id_or_name).cloned().unwrap_or(Err(TingError::NotAvailable))
    }

    fn imports(&self, _repo: &Path, file: &str) -> Result<ImportsAnswer, TingError> {
        self.imports.get(file).cloned().unwrap_or(Err(TingError::NotAvailable))
    }

    fn symbols_in(&self, _repo: &Path, file: &str) -> Result<SymbolsInAnswer, TingError> {
        self.symbols_in.get(file).cloned().unwrap_or(Err(TingError::NotAvailable))
    }
}
