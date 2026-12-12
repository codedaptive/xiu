use std::path::Path;
use ting::{ImportsAnswer, ModulePathAnswer, SymbolsInAnswer, TingError};

pub trait PartCTing {
    fn module_path(&self, repo: &Path, file: &str, language: &str) -> Result<ModulePathAnswer, TingError>;
    fn inline_check(&self, repo: &Path, id_or_name: &str) -> Result<ting::InlineCheckLookup, TingError>;
    fn imports(&self, repo: &Path, file: &str) -> Result<ImportsAnswer, TingError>;
    fn symbols_in(&self, repo: &Path, file: &str) -> Result<SymbolsInAnswer, TingError>;
}
