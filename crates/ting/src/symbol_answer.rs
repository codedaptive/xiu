use crate::found_symbol::FoundSymbol;
use crate::symbol_place::SymbolPlace;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SymbolAnswer {
    Found(FoundSymbol),
    Ambiguous(Vec<SymbolPlace>),
    Stale { hash: String },
    NotIndexed { id: String, file: String, hash: String },
    NotFound { message: String },
}
