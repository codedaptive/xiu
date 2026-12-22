use std::cell::RefCell;
use std::collections::HashMap;
use crate::Ting;
use crate::{
    ChangedAnswer, ImportsAnswer, InlineCheckLookup, Lookup, ModulePathAnswer, OrphanedByAnswer,
    ParseCheckAnswer, Part, ReachableAnswer, ReferencesAnswer, SymbolAnswer, SymbolsInAnswer, TingError,
};
use std::path::Path;

#[derive(Default)]
pub struct FakeTing {
    pub unavailable: bool,
    pub unavailable_parts: Vec<Part>,
    pub symbols: HashMap<String, Result<SymbolAnswer, TingError>>,
    pub references: HashMap<String, Result<Lookup<ReferencesAnswer>, TingError>>,
    pub reachable: HashMap<String, Result<Lookup<ReachableAnswer>, TingError>>,
    pub orphaned_by: HashMap<Vec<String>, Result<Lookup<OrphanedByAnswer>, TingError>>,
    pub module_paths: HashMap<(String, String), Result<ModulePathAnswer, TingError>>,
    pub imports: HashMap<String, Result<ImportsAnswer, TingError>>,
    pub symbols_in: HashMap<String, Result<SymbolsInAnswer, TingError>>,
    pub inline_checks: HashMap<String, Result<InlineCheckLookup, TingError>>,
    pub parse_checks: HashMap<Vec<u8>, Result<ParseCheckAnswer, TingError>>,
    pub parse: Option<Result<ParseCheckAnswer, TingError>>,
    pub change: Option<Result<ChangedAnswer, TingError>>,
    pub changed: RefCell<Vec<Vec<String>>>,
    pub parse_check_paths: RefCell<Vec<String>>,
}

impl Ting for FakeTing {
    fn answers(&self, part: Part) -> bool {
        !self.unavailable && !self.unavailable_parts.contains(&part)
    }

    fn symbol(&self, _: &Path, id_or_name: &str) -> Result<SymbolAnswer, TingError> {
        self.symbols.get(id_or_name).cloned().unwrap_or(Err(TingError::NotAvailable))
    }

    fn symbols_in(&self, _: &Path, file: &str) -> Result<SymbolsInAnswer, TingError> {
        self.symbols_in.get(file).cloned().unwrap_or(Err(TingError::NotAvailable))
    }

    fn parse_check(&self, _: &Path, path: &str, content: &[u8]) -> Result<ParseCheckAnswer, TingError> {
        self.parse_check_paths.borrow_mut().push(path.to_string());
        self.parse_checks.get(content).or(self.parse.as_ref()).cloned().unwrap_or(Ok(ParseCheckAnswer::Parses))
    }

    fn changed(&self, _: &Path, paths: &[&str]) -> Result<ChangedAnswer, TingError> {
        let accepted: Vec<_> = paths.iter().map(|s| s.to_string()).collect();
        self.changed.borrow_mut().push(accepted.clone());
        self.change.clone().unwrap_or(Ok(ChangedAnswer { accepted, refused: vec![] }))
    }

    fn references(&self, _: &Path, id_or_name: &str) -> Result<Lookup<ReferencesAnswer>, TingError> {
        self.references.get(id_or_name).cloned().unwrap_or(Err(TingError::NotAvailable))
    }

    fn reachable(&self, _: &Path, id_or_name: &str) -> Result<Lookup<ReachableAnswer>, TingError> {
        self.reachable.get(id_or_name).cloned().unwrap_or(Err(TingError::NotAvailable))
    }

    fn orphaned_by(&self, _: &Path, ids: &[&str]) -> Result<Lookup<OrphanedByAnswer>, TingError> {
        self.orphaned_by.get(&ids.iter().map(|s| s.to_string()).collect::<Vec<_>>()).cloned().unwrap_or(Err(TingError::NotAvailable))
    }

    fn module_path(&self, _: &Path, file: &str, language: &str) -> Result<ModulePathAnswer, TingError> {
        self.module_paths.get(&(file.into(), language.into())).cloned().unwrap_or(Err(TingError::NotAvailable))
    }

    fn imports(&self, _: &Path, file: &str) -> Result<ImportsAnswer, TingError> {
        self.imports.get(file).cloned().unwrap_or(Err(TingError::NotAvailable))
    }

    fn inline_check(&self, _: &Path, id_or_name: &str) -> Result<InlineCheckLookup, TingError> {
        self.inline_checks.get(id_or_name).cloned().unwrap_or(Err(TingError::NotAvailable))
    }
}
