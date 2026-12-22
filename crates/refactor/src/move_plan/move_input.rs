use std::collections::{BTreeMap, BTreeSet};
use ting::{FileModulePath, FileSymbol, ImportLine, SymbolPlace};

#[derive(Debug)]
pub struct MoveInput<'a> {
    pub source: &'a SymbolPlace,
    pub target: &'a str,
    pub language: &'a str,
    pub importers: BTreeSet<String>,
    pub modules: BTreeMap<String, FileModulePath>,
    pub imports: BTreeMap<String, Vec<ImportLine>>,
    pub symbols: BTreeMap<String, Vec<FileSymbol>>,
    pub contents: BTreeMap<String, String>,
    pub separators: BTreeMap<String, String>,
    pub folder_has_init: bool,
    pub siblings_have_init: bool,
    pub init_path: String,
}
