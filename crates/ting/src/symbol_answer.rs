// Ting's answer to A1 `symbol`.
use crate::found_symbol::FoundSymbol;
use crate::symbol_place::SymbolPlace;

/// Ting's answer to A1 `symbol <id or name>`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SymbolAnswer {
    /// One symbol matched.
    Found(FoundSymbol),
    /// The name matched more than one symbol; each candidate's place, without source.
    Ambiguous(Vec<SymbolPlace>),
    /// The file on disk changed since Ting indexed it. Ting gives only the disk `hash` then: no lines, no bytes,
    /// no source, so a stale answer carries nothing that could be read as the symbol's place.
    Stale { hash: String },
    /// Nothing matched; `message` is Ting's text saying so.
    NotFound { message: String },
}
