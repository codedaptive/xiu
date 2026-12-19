use crate::symbol_place::SymbolPlace;

#[derive(serde::Deserialize)]
pub(crate) struct Candidates {
    pub(crate) candidates: Vec<SymbolPlace>,
}
