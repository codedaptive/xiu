use crate::Ting;
use crate::{
    ChangedAnswer, ImportsAnswer, InlineCheckLookup, Lookup, ModulePathAnswer, OrphanedByAnswer,
    ParseCheckAnswer, Part, ReachableAnswer, ReferencesAnswer, SymbolAnswer, SymbolsInAnswer, TingError,
};
use std::path::Path;

pub struct LiveTing;

impl Ting for LiveTing {
    fn answers(&self, part: Part) -> bool {
        crate::answers(part)
    }

    fn symbol(&self, repo: &Path, id_or_name: &str) -> Result<SymbolAnswer, TingError> {
        crate::symbol(repo, id_or_name)
    }

    fn symbols_in(&self, repo: &Path, file: &str) -> Result<SymbolsInAnswer, TingError> {
        crate::symbols_in(repo, file)
    }

    fn parse_check(&self, repo: &Path, path: &str, content: &[u8]) -> Result<ParseCheckAnswer, TingError> {
        crate::parse_check(repo, path, content)
    }

    fn changed(&self, repo: &Path, paths: &[&str]) -> Result<ChangedAnswer, TingError> {
        crate::changed(repo, paths)
    }

    fn references(&self, repo: &Path, id_or_name: &str) -> Result<Lookup<ReferencesAnswer>, TingError> {
        crate::references(repo, id_or_name)
    }

    fn reachable(&self, repo: &Path, id_or_name: &str) -> Result<Lookup<ReachableAnswer>, TingError> {
        crate::reachable(repo, id_or_name)
    }

    fn orphaned_by(&self, repo: &Path, ids: &[&str]) -> Result<Lookup<OrphanedByAnswer>, TingError> {
        crate::orphaned_by(repo, ids)
    }

    fn module_path(&self, repo: &Path, file: &str, language: &str) -> Result<ModulePathAnswer, TingError> {
        crate::module_path(repo, file, language)
    }

    fn imports(&self, repo: &Path, file: &str) -> Result<ImportsAnswer, TingError> {
        crate::imports(repo, file)
    }

    fn inline_check(&self, repo: &Path, id_or_name: &str) -> Result<InlineCheckLookup, TingError> {
        crate::inline_check(repo, id_or_name)
    }
}
