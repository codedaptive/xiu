use std::cell::RefCell;
use std::collections::HashMap;
use ting::{
    ChangedAnswer, ImportsAnswer, Lookup, ModulePathAnswer, OrphanedByAnswer, ParseCheckAnswer,
    ReachableAnswer, ReferencesAnswer, SymbolAnswer, SymbolsInAnswer, TingError,
};

#[derive(Default)]
pub struct FakeTing {
    pub unavailable: bool,
    pub symbols: HashMap<String, Result<SymbolAnswer, TingError>>,
    pub references: HashMap<String, Result<Lookup<ReferencesAnswer>, TingError>>,
    pub reachable: HashMap<String, Result<Lookup<ReachableAnswer>, TingError>>,
    pub orphaned_by: HashMap<Vec<String>, Result<Lookup<OrphanedByAnswer>, TingError>>,
    pub module_paths: HashMap<(String, String), Result<ModulePathAnswer, TingError>>,
    pub inline_checks: HashMap<String, Result<ting::InlineCheckLookup, TingError>>,
    pub imports: HashMap<String, Result<ImportsAnswer, TingError>>,
    pub symbols_in: HashMap<String, Result<SymbolsInAnswer, TingError>>,
    pub parse: Option<Result<ParseCheckAnswer, TingError>>,
    pub change: Option<Result<ChangedAnswer, TingError>>,
    pub changed: RefCell<Vec<Vec<String>>>,
}
