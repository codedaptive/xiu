use std::collections::{BTreeMap, BTreeSet};
use ting::{FileModulePath, FileSymbol, ImportLine, SymbolPlace};

#[derive(Debug)]
pub(super) struct MoveAnswers<'a> {
    pub source: &'a SymbolPlace,
    pub target: &'a str,
    pub language: &'static str,
    pub importers: BTreeSet<String>,
    pub modules: BTreeMap<String, FileModulePath>,
    pub imports: BTreeMap<String, Vec<ImportLine>>,
    pub symbols: BTreeMap<String, Vec<FileSymbol>>,
}
