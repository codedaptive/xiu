use crate::fake_ting::FakeTing;
use ting::{SymbolAnswer, TingError};

impl FakeTing {
    /// This Ting, giving `symbol` to every `symbol` call.
    pub(crate) fn with_symbol(self, symbol: Result<SymbolAnswer, TingError>) -> Self {
        Self { symbol, ..self }
    }
}
