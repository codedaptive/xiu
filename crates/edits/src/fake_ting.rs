use std::cell::RefCell;
use ting::{ChangedAnswer, ParseCheckAnswer, SymbolAnswer, TingError};

/// The unit tests' Ting: whether it answers part A, the `symbol` answer it gives, the parse-check answer it gives,
/// the `changed` answer it gives, and the paths of each `changed` call, in order.
pub(crate) struct FakeTing {
    pub(crate) answers_a: bool,
    pub(crate) symbol: Result<SymbolAnswer, TingError>,
    pub(crate) check: Result<ParseCheckAnswer, TingError>,
    pub(crate) changed: Result<ChangedAnswer, TingError>,
    pub(crate) calls: RefCell<Vec<Vec<String>>>,
}

impl FakeTing {
    /// A Ting that answers part A, finds every content parses, and answers `changed` with an empty accepted list
    /// and no refusals; `symbol` is not available.
    pub(crate) fn parses() -> Self {
        Self::checking(true, Ok(ParseCheckAnswer::Parses))
    }

    /// A Ting that answers part A or not, gives `check` to every parse check, and answers `changed` with an empty
    /// accepted list and no refusals; `symbol` is not available.
    pub(crate) fn checking(answers_a: bool, check: Result<ParseCheckAnswer, TingError>) -> Self {
        Self {
            answers_a,
            symbol: Err(TingError::NotAvailable),
            check,
            changed: Ok(ChangedAnswer { accepted: Vec::new(), refused: Vec::new() }),
            calls: RefCell::new(Vec::new()),
        }
    }

    /// This Ting, giving `symbol` to every `symbol` call.
    pub(crate) fn with_symbol(self, symbol: Result<SymbolAnswer, TingError>) -> Self {
        Self { symbol, ..self }
    }
}
