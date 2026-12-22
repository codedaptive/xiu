use crate::{RemovedSymbol, SymbolLineRange};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SymbolCut {
    pub symbol: SymbolLineRange,
    pub text: String,
    pub removed: RemovedSymbol,
}
