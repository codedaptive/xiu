use crate::{
    ChangedAnswer, ImportsAnswer, InlineCheckLookup, Lookup, ModulePathAnswer, OrphanedByAnswer,
    ParseCheckAnswer, Part, ReachableAnswer, ReferencesAnswer, SymbolAnswer, SymbolsInAnswer, TingError,
};
use std::path::Path;

pub trait Ting {
    fn answers(&self, part: Part) -> bool;
    fn symbol(&self, repo: &Path, id_or_name: &str) -> Result<SymbolAnswer, TingError>;
    fn symbols_in(&self, repo: &Path, file: &str) -> Result<SymbolsInAnswer, TingError>;
    fn parse_check(&self, repo: &Path, path: &str, content: &[u8]) -> Result<ParseCheckAnswer, TingError>;
    fn changed(&self, repo: &Path, paths: &[&str]) -> Result<ChangedAnswer, TingError>;
    fn references(&self, repo: &Path, id_or_name: &str) -> Result<Lookup<ReferencesAnswer>, TingError>;
    fn reachable(&self, repo: &Path, id_or_name: &str) -> Result<Lookup<ReachableAnswer>, TingError>;
    fn orphaned_by(&self, repo: &Path, ids: &[&str]) -> Result<Lookup<OrphanedByAnswer>, TingError>;
    fn module_path(&self, repo: &Path, file: &str, language: &str) -> Result<ModulePathAnswer, TingError>;
    fn imports(&self, repo: &Path, file: &str) -> Result<ImportsAnswer, TingError>;
    fn inline_check(&self, repo: &Path, id_or_name: &str) -> Result<InlineCheckLookup, TingError>;
}
