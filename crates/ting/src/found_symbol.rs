// One symbol Ting found by A1 `symbol`, with its source.
use crate::symbol_place::SymbolPlace;

/// The one symbol A1 `symbol` found: its place and its source text, read from the file `place.hash` names.
#[derive(Debug, Clone, PartialEq, Eq, serde::Deserialize)]
pub struct FoundSymbol {
    #[serde(flatten)]
    pub place: SymbolPlace,
    pub source: String,
}
